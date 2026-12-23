pub mod origin;
pub mod routes;
pub mod ws;

use crate::state::presentation::PresentationEngine;
use crate::state::remote_session::RemoteSession;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

pub type AssetResolverFn = Arc<dyn Fn(&str) -> Option<(Vec<u8>, String)> + Send + Sync>;

#[derive(Clone)]
pub struct ServerState {
    pub engine: PresentationEngine,
    pub session: RemoteSession,
    pub media_dir: PathBuf,
    pub static_dir: PathBuf,
    pub embedded_assets: Option<AssetResolverFn>,
}

pub async fn bind_local_server(port: u16) -> Result<(TcpListener, SocketAddr), std::io::Error> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;
    Ok((listener, local_addr))
}

pub async fn serve_with_listener(
    listener: TcpListener,
    state: ServerState,
) -> Result<(), std::io::Error> {
    let app = routes::build_router(state);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
}

pub async fn start_local_server(port: u16, state: ServerState) -> Result<(), std::io::Error> {
    let (listener, local_addr) = bind_local_server(port).await?;
    tracing::info!("AxumLocalServer listening on http://{}", local_addr);
    serve_with_listener(listener, state).await
}
