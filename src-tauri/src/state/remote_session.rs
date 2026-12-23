use rand::rngs::OsRng;
use rand::Rng;
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use tokio::sync::{watch, RwLock};
use uuid::Uuid;

const MAX_FAILED_ATTEMPTS: usize = 5;
const RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);

#[derive(Debug, PartialEq, Eq)]
pub enum AuthOutcome {
    Authorized(String),
    InvalidPin,
    RateLimited,
}

struct SessionInner {
    pin: String,
    valid_tokens: HashSet<String>,
    failed_attempts: HashMap<IpAddr, Vec<Instant>>,
}

/// RAII guard that decrements the active `/ws/remote` connection counter on drop.
pub struct ConnectionGuard {
    counter: Arc<AtomicUsize>,
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Clone)]
pub struct RemoteSession {
    inner: Arc<RwLock<SessionInner>>,
    revocation_tx: Arc<watch::Sender<u64>>,
    active_connections: Arc<AtomicUsize>,
}

impl Default for RemoteSession {
    fn default() -> Self {
        Self::new()
    }
}

impl RemoteSession {
    pub fn new() -> Self {
        let (revocation_tx, _) = watch::channel(0u64);
        Self {
            inner: Arc::new(RwLock::new(SessionInner {
                pin: Self::generate_pin(),
                valid_tokens: HashSet::new(),
                failed_attempts: HashMap::new(),
            })),
            revocation_tx: Arc::new(revocation_tx),
            active_connections: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn generate_pin() -> String {
        let mut rng = OsRng;
        format!("{:04}", rng.gen_range(0..10000))
    }

    pub async fn current_pin(&self) -> String {
        self.inner.read().await.pin.clone()
    }

    /// Generates a new 4-digit PIN via `OsRng`, invalidates all existing tokens,
    /// and notifies all live `/ws/remote` connections to close immediately.
    pub async fn regenerate_pin(&self) -> String {
        let new_pin = {
            let mut guard = self.inner.write().await;
            guard.pin = Self::generate_pin();
            guard.valid_tokens.clear();
            guard.pin.clone()
        };
        self.revocation_tx.send_modify(|gen| {
            *gen = gen.wrapping_add(1);
        });
        new_pin
    }

    pub fn subscribe_revocation(&self) -> watch::Receiver<u64> {
        self.revocation_tx.subscribe()
    }

    pub fn track_connection(&self) -> ConnectionGuard {
        self.active_connections.fetch_add(1, Ordering::SeqCst);
        ConnectionGuard {
            counter: Arc::clone(&self.active_connections),
        }
    }

    pub fn active_connection_count(&self) -> usize {
        self.active_connections.load(Ordering::SeqCst)
    }

    pub async fn authenticate(&self, ip: IpAddr, candidate_pin: &str) -> AuthOutcome {
        let mut guard = self.inner.write().await;
        let SessionInner {
            pin,
            valid_tokens,
            failed_attempts,
        } = &mut *guard;
        let now = Instant::now();

        let attempts = failed_attempts.entry(ip).or_default();
        attempts.retain(|&ts| now.duration_since(ts) < RATE_LIMIT_WINDOW);

        if attempts.len() >= MAX_FAILED_ATTEMPTS {
            return AuthOutcome::RateLimited;
        }

        let matches_pin: bool = candidate_pin.as_bytes().ct_eq(pin.as_bytes()).into();
        if matches_pin {
            attempts.clear();
            let token = Uuid::new_v4().to_string();
            valid_tokens.insert(token.clone());
            AuthOutcome::Authorized(token)
        } else {
            attempts.push(now);
            AuthOutcome::InvalidPin
        }
    }

    pub async fn verify_token(&self, token: &str) -> bool {
        self.inner.read().await.valid_tokens.contains(token)
    }

    pub async fn active_token_count(&self) -> usize {
        self.inner.read().await.valid_tokens.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[tokio::test]
    async fn enforces_pin_validation_rate_limiting_revocation_and_connection_count() {
        let session = RemoteSession::new();
        let ip = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 25));
        let pin = session.current_pin().await;
        assert_eq!(pin.len(), 4);

        let wrong_pin = if pin == "0000" { "9999" } else { "0000" };
        for _ in 0..5 {
            assert_eq!(
                session.authenticate(ip, wrong_pin).await,
                AuthOutcome::InvalidPin
            );
        }
        assert_eq!(
            session.authenticate(ip, &pin).await,
            AuthOutcome::RateLimited
        );

        let mut rev_rx = session.subscribe_revocation();
        assert_eq!(*rev_rx.borrow(), 0);

        let ip2 = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 26));
        match session.authenticate(ip2, &pin).await {
            AuthOutcome::Authorized(token) => {
                assert!(session.verify_token(&token).await);

                let guard = session.track_connection();
                assert_eq!(session.active_connection_count(), 1);
                drop(guard);
                assert_eq!(session.active_connection_count(), 0);

                session.regenerate_pin().await;
                assert!(!session.verify_token(&token).await);
                assert!(rev_rx.has_changed().unwrap_or(false));
                assert_eq!(*rev_rx.borrow_and_update(), 1);
            }
            other => panic!("Expected Authorized, got {other:?}"),
        }
    }
}
