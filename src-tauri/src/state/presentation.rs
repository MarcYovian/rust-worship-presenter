use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Live,
    ClearText,
    BlackScreen,
    Logo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackgroundType {
    Solid,
    Image,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackdropMode {
    None,
    Gradient,
    Box,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectorStyle {
    pub background_type: BackgroundType,
    pub background_color: String,
    #[serde(default)]
    pub background_media: Option<String>,
    pub font_family: String,
    pub font_size_px: u32,
    pub text_color: String,
    pub text_align: TextAlign,
    pub text_shadow: String,
    pub padding_percent: u32,
}

impl Default for ProjectorStyle {
    fn default() -> Self {
        Self {
            background_type: BackgroundType::Solid,
            background_color: "#0b0e14".to_string(),
            background_media: None,
            font_family: "Plus Jakarta Sans".to_string(),
            font_size_px: 64,
            text_color: "#ffffff".to_string(),
            text_align: TextAlign::Center,
            text_shadow: "0 4px 16px rgba(0,0,0,0.75)".to_string(),
            padding_percent: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsLowerThirdStyle {
    pub font_family: String,
    pub font_size_px: u32,
    pub text_color: String,
    pub max_lines: u32,
    pub auto_fit_long_text: bool,
    pub bottom_margin_px: u32,
    pub backdrop_mode: BackdropMode,
    pub backdrop_color: String,
    pub backdrop_radius_px: u32,
    pub text_shadow: String,
}

impl Default for ObsLowerThirdStyle {
    fn default() -> Self {
        Self {
            font_family: "Plus Jakarta Sans".to_string(),
            font_size_px: 40,
            text_color: "#ffffff".to_string(),
            max_lines: 2,
            auto_fit_long_text: true,
            bottom_margin_px: 48,
            backdrop_mode: BackdropMode::None,
            backdrop_color: "rgba(11,14,20,0.55)".to_string(),
            backdrop_radius_px: 12,
            text_shadow: "0 2px 8px rgba(0,0,0,0.9)".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub projector_style: ProjectorStyle,
    pub obs_lower_third_style: ObsLowerThirdStyle,
    #[serde(default)]
    pub logo_media_path: Option<String>,
}

impl Theme {
    pub fn default_dark() -> Self {
        Self {
            id: "theme_default".to_string(),
            name: "Default Worship Dark".to_string(),
            is_default: true,
            projector_style: ProjectorStyle::default(),
            obs_lower_third_style: ObsLowerThirdStyle::default(),
            logo_media_path: None,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_dark()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideEntry {
    pub index: usize,
    pub section_type: String,
    pub section_label: String,
    pub text: String,
    #[serde(default)]
    pub reference: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleItemSummary {
    pub id: String,
    pub item_type: String,
    pub title: String,
    #[serde(default)]
    pub reference_id: Option<String>,
    #[serde(default)]
    pub theme_id: Option<String>,
    pub slides: Vec<SlideEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDetail {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub service_date: Option<String>,
    pub items: Vec<ScheduleItemSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationState {
    pub active_schedule_id: Option<String>,
    pub active_item_id: Option<String>,
    pub active_item_title: String,
    pub active_section_label: String,
    pub active_slide_index: usize,
    pub total_slides: usize,
    pub current_slide_text: String,
    pub current_slide_reference: Option<String>,
    pub next_slide_text: Option<String>,
    pub display_mode: DisplayMode,
    pub active_theme_id: String,
    pub low_gpu_preview: bool,
}

impl Default for PresentationState {
    fn default() -> Self {
        Self {
            active_schedule_id: None,
            active_item_id: None,
            active_item_title: String::new(),
            active_section_label: String::new(),
            active_slide_index: 0,
            total_slides: 0,
            current_slide_text: String::new(),
            current_slide_reference: None,
            next_slide_text: None,
            display_mode: DisplayMode::Live,
            active_theme_id: "theme_default".to_string(),
            low_gpu_preview: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum ServerEvent {
    StateSnapshot {
        state: PresentationState,
        active_schedule: Option<ScheduleDetail>,
        active_theme: Option<Box<Theme>>,
    },
    PresentationUpdated {
        state: PresentationState,
    },
    ScheduleUpdated {
        schedule: ScheduleDetail,
    },
    ThemeUpdated {
        theme: Box<Theme>,
    },
    Error {
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum RemoteCommand {
    NextSlide,
    PrevSlide,
    SelectScheduleItem { item_id: String, slide_index: usize },
    SelectSlideIndex { slide_index: usize },
    SetDisplayMode { mode: DisplayMode },
}

#[derive(Clone)]
pub struct PresentationEngine {
    state: Arc<RwLock<PresentationState>>,
    schedule: Arc<RwLock<Option<ScheduleDetail>>>,
    ad_hoc_item: Arc<RwLock<Option<ScheduleItemSummary>>>,
    theme: Arc<RwLock<Option<Theme>>>,
    tx: broadcast::Sender<ServerEvent>,
}

impl Default for PresentationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PresentationEngine {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self {
            state: Arc::new(RwLock::new(PresentationState::default())),
            schedule: Arc::new(RwLock::new(None)),
            ad_hoc_item: Arc::new(RwLock::new(None)),
            theme: Arc::new(RwLock::new(Some(Theme::default_dark()))),
            tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerEvent> {
        self.tx.subscribe()
    }

    pub async fn snapshot(&self) -> ServerEvent {
        let state = self.state.read().await.clone();
        let active_schedule = self.schedule.read().await.clone();
        let active_theme = self.theme.read().await.clone().map(Box::new);
        ServerEvent::StateSnapshot {
            state,
            active_schedule,
            active_theme,
        }
    }

    pub async fn current_state(&self) -> PresentationState {
        self.state.read().await.clone()
    }

    pub async fn set_active_theme(&self, theme: Theme) -> Theme {
        {
            let mut theme_guard = self.theme.write().await;
            *theme_guard = Some(theme.clone());
        }

        let updated_state = {
            let mut state = self.state.write().await;
            state.active_theme_id = theme.id.clone();
            state.clone()
        };

        let _ = self.tx.send(ServerEvent::ThemeUpdated {
            theme: Box::new(theme.clone()),
        });
        let _ = self.tx.send(ServerEvent::PresentationUpdated {
            state: updated_state,
        });
        theme
    }

    pub async fn load_schedule(&self, schedule: ScheduleDetail) -> PresentationState {
        {
            let mut ad_hoc_guard = self.ad_hoc_item.write().await;
            *ad_hoc_guard = None;
        }
        {
            let mut sched_guard = self.schedule.write().await;
            *sched_guard = Some(schedule.clone());
        }

        let cloned = {
            let mut state = self.state.write().await;
            state.active_schedule_id = Some(schedule.id.clone());
            if let Some(first_item) = schedule.items.first() {
                Self::apply_item_slide(&mut state, first_item, 0);
                Self::apply_slide_transition_mode_rule(&mut state);
            } else {
                state.active_item_id = None;
                state.active_item_title.clear();
                state.active_section_label.clear();
                state.active_slide_index = 0;
                state.total_slides = 0;
                state.current_slide_text.clear();
                state.current_slide_reference = None;
                state.next_slide_text = None;
            }
            state.clone()
        };

        let _ = self.tx.send(ServerEvent::ScheduleUpdated { schedule });
        let _ = self.tx.send(ServerEvent::PresentationUpdated {
            state: cloned.clone(),
        });
        cloned
    }

    /// Projects a song, Bible passage, or announcement directly without replacing the
    /// active schedule, while strictly obeying FR-005 display mode lock rules.
    pub async fn present_ad_hoc_item(
        &self,
        item: ScheduleItemSummary,
        slide_index: usize,
    ) -> PresentationState {
        {
            let mut ad_hoc_guard = self.ad_hoc_item.write().await;
            *ad_hoc_guard = Some(item.clone());
        }

        let cloned = {
            let mut state = self.state.write().await;
            Self::apply_item_slide(&mut state, &item, slide_index);
            Self::apply_slide_transition_mode_rule(&mut state);
            state.clone()
        };

        let _ = self.tx.send(ServerEvent::PresentationUpdated {
            state: cloned.clone(),
        });
        cloned
    }

    pub async fn set_low_gpu_preview(&self, enabled: bool) -> PresentationState {
        let cloned = {
            let mut state = self.state.write().await;
            state.low_gpu_preview = enabled;
            state.clone()
        };

        let _ = self.tx.send(ServerEvent::PresentationUpdated {
            state: cloned.clone(),
        });
        cloned
    }

    /// Executes a presentation mutation command and broadcasts the updated state.
    ///
    /// Enforces FR-005:
    /// - When `BlackScreen` or `Logo` is active, slide selection updates the
    ///   underlying slide state for operator/stage preview while keeping
    ///   `display_mode` locked until an explicit `SetDisplayMode(Live)` arrives.
    /// - When `ClearText` is active, selecting a new slide automatically restores
    ///   `display_mode` to `Live`.
    pub async fn dispatch(&self, cmd: RemoteCommand) -> PresentationState {
        let schedule_guard = self.schedule.read().await;
        let mut ad_hoc_guard = self.ad_hoc_item.write().await;
        let mut state = self.state.write().await;

        match cmd {
            RemoteCommand::SetDisplayMode { mode } => {
                state.display_mode = mode;
            }
            RemoteCommand::SelectScheduleItem {
                item_id,
                slide_index,
            } => {
                if let Some(schedule) = schedule_guard.as_ref() {
                    if let Some(item) = schedule.items.iter().find(|i| i.id == item_id) {
                        *ad_hoc_guard = None;
                        Self::apply_item_slide(&mut state, item, slide_index);
                        Self::apply_slide_transition_mode_rule(&mut state);
                    }
                }
            }
            RemoteCommand::SelectSlideIndex { slide_index } => {
                if let Some(item) = Self::resolve_active_item(
                    &state,
                    schedule_guard.as_ref(),
                    ad_hoc_guard.as_ref(),
                ) {
                    Self::apply_item_slide(&mut state, item, slide_index);
                    Self::apply_slide_transition_mode_rule(&mut state);
                }
            }
            RemoteCommand::NextSlide => {
                if let Some(item) = Self::resolve_active_item(
                    &state,
                    schedule_guard.as_ref(),
                    ad_hoc_guard.as_ref(),
                ) {
                    if !item.slides.is_empty() && state.active_slide_index + 1 < item.slides.len() {
                        let next_idx = state.active_slide_index + 1;
                        Self::apply_item_slide(&mut state, item, next_idx);
                        Self::apply_slide_transition_mode_rule(&mut state);
                    }
                }
            }
            RemoteCommand::PrevSlide => {
                if let Some(item) = Self::resolve_active_item(
                    &state,
                    schedule_guard.as_ref(),
                    ad_hoc_guard.as_ref(),
                ) {
                    if !item.slides.is_empty() && state.active_slide_index > 0 {
                        let prev_idx = state.active_slide_index - 1;
                        Self::apply_item_slide(&mut state, item, prev_idx);
                        Self::apply_slide_transition_mode_rule(&mut state);
                    }
                }
            }
        }

        let cloned = state.clone();
        drop(state);
        drop(ad_hoc_guard);
        drop(schedule_guard);

        let _ = self.tx.send(ServerEvent::PresentationUpdated {
            state: cloned.clone(),
        });
        cloned
    }

    fn resolve_active_item<'a>(
        state: &PresentationState,
        schedule: Option<&'a ScheduleDetail>,
        ad_hoc: Option<&'a ScheduleItemSummary>,
    ) -> Option<&'a ScheduleItemSummary> {
        let active_id = state.active_item_id.as_deref()?;
        if let Some(item) = ad_hoc {
            if item.id == active_id {
                return Some(item);
            }
        }
        schedule.and_then(|s| s.items.iter().find(|i| i.id == active_id))
    }

    fn apply_slide_transition_mode_rule(state: &mut PresentationState) {
        if state.display_mode == DisplayMode::ClearText {
            state.display_mode = DisplayMode::Live;
        }
        // BlackScreen and Logo intentionally remain locked until manually disabled.
    }

    fn apply_item_slide(
        state: &mut PresentationState,
        item: &ScheduleItemSummary,
        requested_index: usize,
    ) {
        state.active_item_id = Some(item.id.clone());
        state.active_item_title = item.title.clone();
        state.total_slides = item.slides.len();

        if item.slides.is_empty() {
            state.active_slide_index = 0;
            state.active_section_label.clear();
            state.current_slide_text.clear();
            state.current_slide_reference = None;
            state.next_slide_text = None;
            return;
        }

        let clamped = requested_index.min(item.slides.len() - 1);
        let current = &item.slides[clamped];
        state.active_slide_index = clamped;
        state.active_section_label = current.section_label.clone();
        state.current_slide_text = current.text.clone();
        state.current_slide_reference = current.reference.clone();
        state.next_slide_text = item.slides.get(clamped + 1).map(|s| s.text.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_schedule() -> ScheduleDetail {
        ScheduleDetail {
            id: "sched_1".into(),
            name: "Ibadah Minggu".into(),
            service_date: Some("2026-12-20".into()),
            items: vec![ScheduleItemSummary {
                id: "item_1".into(),
                item_type: "song".into(),
                title: "Besar Setia-Mu".into(),
                reference_id: Some("song_1".into()),
                theme_id: None,
                slides: vec![
                    SlideEntry {
                        index: 0,
                        section_type: "verse".into(),
                        section_label: "Verse 1".into(),
                        text: "Besar setia-Mu, ya Tuhan Bapaku".into(),
                        reference: None,
                    },
                    SlideEntry {
                        index: 1,
                        section_type: "chorus".into(),
                        section_label: "Chorus".into(),
                        text: "Besar setia-Mu, besar setia-Mu".into(),
                        reference: None,
                    },
                ],
            }],
        }
    }

    #[tokio::test]
    async fn black_screen_and_logo_stay_locked_when_changing_slides() {
        let engine = PresentationEngine::new();
        engine.load_schedule(sample_schedule()).await;

        let s1 = engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::BlackScreen,
            })
            .await;
        assert_eq!(s1.display_mode, DisplayMode::BlackScreen);

        let s2 = engine.dispatch(RemoteCommand::NextSlide).await;
        assert_eq!(s2.active_slide_index, 1);
        assert_eq!(s2.current_slide_text, "Besar setia-Mu, besar setia-Mu");
        assert_eq!(s2.display_mode, DisplayMode::BlackScreen);

        let s3 = engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::Logo,
            })
            .await;
        assert_eq!(s3.display_mode, DisplayMode::Logo);

        let s4 = engine.dispatch(RemoteCommand::PrevSlide).await;
        assert_eq!(s4.active_slide_index, 0);
        assert_eq!(s4.display_mode, DisplayMode::Logo);

        let s5 = engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::Live,
            })
            .await;
        assert_eq!(s5.display_mode, DisplayMode::Live);
    }

    #[tokio::test]
    async fn clear_text_returns_to_live_when_selecting_new_slide() {
        let engine = PresentationEngine::new();
        engine.load_schedule(sample_schedule()).await;

        let cleared = engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::ClearText,
            })
            .await;
        assert_eq!(cleared.display_mode, DisplayMode::ClearText);

        let next = engine.dispatch(RemoteCommand::NextSlide).await;
        assert_eq!(next.active_slide_index, 1);
        assert_eq!(next.display_mode, DisplayMode::Live);
    }

    #[tokio::test]
    async fn ad_hoc_item_supports_navigation_and_obeys_fr005_locks() {
        let engine = PresentationEngine::new();
        engine.load_schedule(sample_schedule()).await;

        engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::BlackScreen,
            })
            .await;

        let bible_item = ScheduleItemSummary {
            id: "adhoc_bible".into(),
            item_type: "bible".into(),
            title: "Yohanes 3:16-17".into(),
            reference_id: None,
            theme_id: None,
            slides: vec![
                SlideEntry {
                    index: 0,
                    section_type: "other".into(),
                    section_label: "Yohanes 3:16".into(),
                    text: "Karena begitu besar kasih Allah".into(),
                    reference: Some("Yohanes 3:16 (TB)".into()),
                },
                SlideEntry {
                    index: 1,
                    section_type: "other".into(),
                    section_label: "Yohanes 3:17".into(),
                    text: "Sebab Allah mengutus Anak-Nya".into(),
                    reference: Some("Yohanes 3:17 (TB)".into()),
                },
            ],
        };

        let s1 = engine.present_ad_hoc_item(bible_item.clone(), 0).await;
        assert_eq!(s1.display_mode, DisplayMode::BlackScreen);
        assert_eq!(
            s1.current_slide_reference.as_deref(),
            Some("Yohanes 3:16 (TB)")
        );

        let s2 = engine.dispatch(RemoteCommand::NextSlide).await;
        assert_eq!(s2.active_slide_index, 1);
        assert_eq!(s2.display_mode, DisplayMode::BlackScreen);
        assert_eq!(
            s2.current_slide_reference.as_deref(),
            Some("Yohanes 3:17 (TB)")
        );

        engine
            .dispatch(RemoteCommand::SetDisplayMode {
                mode: DisplayMode::ClearText,
            })
            .await;
        let s3 = engine.present_ad_hoc_item(bible_item, 0).await;
        assert_eq!(s3.display_mode, DisplayMode::Live);
    }

    #[test]
    fn theme_styles_match_migration_seed_json() {
        let proj_json = r##"{"backgroundType":"solid","backgroundColor":"#0b0e14","backgroundMedia":null,"fontFamily":"Plus Jakarta Sans","fontSizePx":64,"textColor":"#ffffff","textAlign":"center","textShadow":"0 4px 16px rgba(0,0,0,0.75)","paddingPercent":8}"##;
        let obs_json = r##"{"fontFamily":"Plus Jakarta Sans","fontSizePx":40,"textColor":"#ffffff","maxLines":2,"autoFitLongText":true,"bottomMarginPx":48,"backdropMode":"none","backdropColor":"rgba(11,14,20,0.55)","backdropRadiusPx":12,"textShadow":"0 2px 8px rgba(0,0,0,0.9)"}"##;

        let proj: ProjectorStyle = serde_json::from_str(proj_json).expect("valid projector json");
        let obs: ObsLowerThirdStyle = serde_json::from_str(obs_json).expect("valid obs json");
        assert_eq!(proj, ProjectorStyle::default());
        assert_eq!(obs, ObsLowerThirdStyle::default());
    }
}
