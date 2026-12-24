use crate::audio::downloads::DownloadManager;
use crate::audio::hifz::HifzTrainer;
use crate::audio::sync::{ActiveSync, SyncEngine};
use crate::data::khatma::{build_khatma_schedule, today_epoch_day, KhatmaWird};
use crate::data::prayer::{compute_prayer_times_now, DailyPrayerTimes};
use crate::data::quran::{QuranDataset, SearchHit};
use crate::data::reciter_meta::{
    fallback_reciters, normalize_reciter_search, ReciterEntry,
};
use crate::storage::{read_state, write_state, KhatmaPlan, PersistedState, Playlist};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppView {
    Home,
    Reader,
    Mushaf3D,
    Khatma,
    Hifz,
    Adhkar,
    Prayer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarTab {
    AllSurahs,
    Favorites,
    Playlists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DockPopover {
    None,
    Volume,
    SurahPicker,
    ReciterStyles,
    AmbientMixer,
    SleepTimer,
    DownloadManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    Themes,
    Backgrounds,
    ReadingSync,
    AudioStorage,
    SystemPerf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Reciters,
    Settings,
    Tafsir,
    Playlist,
    AmbientLock,
    HelpGuide,
    ShareCard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScrollArea {
    Sidebar,
    Khatma,
    Reciters,
    Help,
    Reader,
    Settings,
    Adhkar,
    SurahPicker,
    Downloads,
    ReciterStyles,
    Tafsir,
    Playlists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextFocus {
    None,
    SidebarSearch,
    DockSurahSearch,
    DlSurahSearch,
    ReciterSearch,
    NewPlaylistName,
    KhatmaCustomDays,
    HifzFromAyah,
    HifzToAyah,
}

#[derive(Debug, Clone)]
pub struct SpringF32 {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl SpringF32 {
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn step(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.001, 0.033);
        let force = (self.target - self.value) * self.stiffness;
        let accel = force - self.velocity * self.damping;
        self.velocity += accel * dt;
        self.value += self.velocity * dt;
        if (self.target - self.value).abs() < 0.001 && self.velocity.abs() < 0.005 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HitId {
    None,
    WindowBg,
    SwitchView(AppView),
    ToggleSidebar,
    OpenSettings,
    OpenRecitersModal,
    ToggleZenMode,
    PinSurah(u16),
    SidebarTabBtn(SidebarTab),
    SidebarSurah(u16, u16), // surah, ayah
    ToggleFavSurah(u16),
    SelectPlaylist(usize),
    SelectPlaylistSurah(u16),
    FocusInput(TextFocus),
    CoverflowPrev,
    CoverflowNext,
    CoverflowDot(usize),
    CoverflowCard(usize),
    FridayListen,
    FridayRead,
    // Reader
    ReaderAddToPlaylist,
    ReaderToggleMode,
    ReaderFontDec,
    ReaderFontInc,
    ReaderToggleFav,
    ReaderPrevSurah,
    ReaderNextSurah,
    ReaderReturnToReciter,
    ReaderTextCanvas,
    // Player dock & popovers
    TogglePopover(DockPopover),
    ClosePopover,
    DockSurahPick(u16),
    DockVariantPick(String),
    AmbientSlider(usize),
    AmbientMuteAll,
    SleepPreset(u16), // 0=cancel, 999=end of surah
    DownloadStart(u16),
    DownloadPause(u16),
    DownloadCancel(u16),
    DownloadDelete(u16),
    DownloadOpenFolder,
    DownloadPickFolder,
    RepeatCycle,
    PrevSurah,
    NextSurah,
    SeekBack10,
    SeekFwd10,
    PlayPause,
    SeekSlider,
    ToggleRadio,
    CycleSpeed,
    ToggleMute,
    VolumeSlider,
    CloseModal,
    // Khatma
    KhatmaDaysPreset(u16),
    KhatmaModeToggle,
    KhatmaCreateOrReset,
    KhatmaToggleDayDone(u16),
    KhatmaStartWird(u16, u16),
    // Hifz
    HifzSurahStep(i16),
    HifzRepeatCycle,
    HifzPauseCycle,
    HifzStart,
    HifzStop,
    HifzToggleHide,
    HifzMarkMemorized,
    HifzDownloadSurah,
    HifzSpeed(u8),
    HifzHideRatioCycle,
    HifzRecordToggle,
    HifzPlayRecording,
    // Adhkar & Daily Streak
    AdhkarCategory(crate::data::adhkar::DhikrCategory),
    AdhkarTap(&'static str),
    AdhkarResetCategory,
    WirdGoalCycle,
    // Prayer
    PrayerCityStep(i16),
    PrayerCitySelect(usize),
    PrayerNode(usize),
    // Reciters Modal
    ReciterTypeFilter(usize),
    ReciterRiwayaCycle,
    ReciterEraFilter(usize),
    ReciterFullOnlyToggle,
    ReciterPick(String),
    ReciterFavToggle(String),
    // Settings Modal
    SettingsUploadCustomBg,
    SettingsBgMediaFilter(usize),
    SettingsAutoRotateToggle,
    SettingsAutoRotateInterval(u32),
    SettingsBgRotateNow,
    SettingsBgCategory(usize),
    SettingsBgPreset(String),
    SettingsThemeSwatch(String),
    SettingsGlassSlider,
    SettingsBrightnessSlider,
    SettingsFontSlider,
    SettingsSyncOffsetNudge(i32),
    SettingsSyncOffsetSlider,
    SettingsSyncOffsetReset,
    SettingsSubtitleToggle,
    SettingsZenSyncToggle,
    SettingsPickDownloadDir,
    SettingsOpenDownloadDir,
    SettingsResetDownloadDir,
    SettingsDownloadAllTafsir,
    SettingsSfxToggle,
    SettingsSfxVolumeSlider,
    SettingsSwitchTab(SettingsTab),
    SettingsNotchToggle,
    SettingsNotchAutohideToggle,
    SettingsLockMediaToggle,
    SettingsOpenAmbientLock,
    SettingsBreathingToggle,
    SettingsProgressRingToggle,
    SettingsLowRamToggle,
    SettingsAutostartToggle,
    SettingsResetPositions,
    // Tafsir modal
    TafsirListenFromHere,
    TafsirBookmark,
    TafsirBookmarkColor(&'static str),
    TafsirRemoveBookmark,
    TafsirOpenShareCard,
    TafsirCopyAyah,
    // Share Card modal
    ShareCardStyle(u8),
    ShareCardExportPng,
    ShareCardCopyText,
    // Playlist modal
    CreatePlaylist,
    ToggleSurahInPlaylist(usize),
    // Ambient lock & Help guide
    CloseAmbientLock,
    OpenHelpGuide,
    OpenHelpSupport,
    HelpTabSelect(u8),
    CopySupport(u8),
    OpenSupportLink,
    Scrollbar(ScrollArea),
    // Auto-update notifications
    UpdateDownload,
    UpdateOpenNotes,
    UpdateDismiss,
    SettingsCheckUpdates,
    // 3D Vintage Mushaf
    Mushaf3dPrevPage,
    Mushaf3dNextPage,
    Mushaf3dGotoPage(u16),
    Mushaf3dStepJuz(i16),
    Mushaf3dStepSurah(i16),
    Mushaf3dCycleLight,
    // Dynamic Island
    NotchToggleExpand,
    NotchCollapse,
    NotchTogglePin,
    NotchOpenApp,
    NotchGotoPage(u8),
    NotchOpenReader,
    NotchOpenPrayer,
    NotchSeekSlider,
    NotchAmbToggle(&'static str),
    NotchAmbMuteAll,
    NotchRadio,
    NotchZen,
}

#[derive(Debug, Clone)]
pub struct HitZone {
    pub id: HitId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tooltip: Option<String>,
    pub is_pointer: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct MagneticSpring {
    pub tx: f32,
    pub ty: f32,
    pub vtx: f32,
    pub vty: f32,
    pub scale: f32,
    pub vscale: f32,
    pub glow: f32,
    pub anim_hover: f32,
    pub impulse: f32,
    pub v_impulse: f32,
    pub target_tx: f32,
    pub target_ty: f32,
    pub target_scale: f32,
    pub target_glow: f32,
    pub seen_frame: u64,
}

impl Default for MagneticSpring {
    fn default() -> Self {
        Self {
            tx: 0.0,
            ty: 0.0,
            vtx: 0.0,
            vty: 0.0,
            scale: 1.0,
            vscale: 0.0,
            glow: 0.0,
            anim_hover: 0.0,
            impulse: 0.0,
            v_impulse: 0.0,
            target_tx: 0.0,
            target_ty: 0.0,
            target_scale: 1.0,
            target_glow: 0.0,
            seen_frame: 0,
        }
    }
}

pub struct AppUiState {
    pub data_dir: PathBuf,
    pub assets_root: PathBuf,
    pub persisted: PersistedState,
    pub quran: QuranDataset,
    pub reciters: Vec<ReciterEntry>,
    pub view: AppView,
    pub sidebar_open: bool,
    pub sidebar_tab: SidebarTab,
    pub sidebar_anim: SpringF32,
    pub active_popover: DockPopover,
    pub active_modal: ActiveModal,
    pub settings_tab: SettingsTab,
    pub zen_mode: bool,
    pub zen_hud_until: Instant,
    pub zen_card_w: f32,
    pub zen_card_h: f32,
    pub reader_verse_by_verse: bool,
    pub reader_scroll_y: f32,
    pub reader_max_scroll: f32,
    pub reader_detached: bool,
    pub reader_active_surah: u16,
    pub sidebar_scroll_y: f32,
    pub sidebar_max_scroll: f32,
    pub khatma_scroll_y: f32,
    pub khatma_max_scroll: f32,
    pub reciters_scroll_y: f32,
    pub reciters_max_scroll: f32,
    pub settings_scroll_y: f32,
    pub settings_max_scroll: f32,
    pub dl_scroll_y: f32,
    pub dl_max_scroll: f32,
    pub surah_picker_scroll_y: f32,
    pub surah_picker_max_scroll: f32,
    pub reciter_styles_scroll_y: f32,
    pub reciter_styles_max_scroll: f32,
    pub tafsir_scroll_y: f32,
    pub tafsir_max_scroll: f32,
    pub playlist_scroll_y: f32,
    pub playlist_max_scroll: f32,

    // Search & text inputs
    pub text_focus: TextFocus,
    pub sidebar_query: String,
    pub sidebar_search_hits: Vec<SearchHit>,
    pub dock_surah_query: String,
    pub dl_surah_query: String,
    pub reciter_query: String,
    pub new_playlist_name: String,
    pub khatma_custom_days: String,
    pub khatma_selected_days: u16,
    pub khatma_mode_read: bool,
    pub hifz_from_text: String,
    pub hifz_to_text: String,

    // Coverflow carousel
    pub coverflow_list: Vec<ReciterEntry>,
    pub coverflow_index: usize,
    pub coverflow_pos: SpringF32,

    // Playback & sync
    pub is_playing: bool,
    pub is_buffering: bool,
    pub radio_active: bool,
    pub radio_buffering: bool,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub has_exact_duration: bool,
    pub ab_loop: Option<(f64, Option<f64>)>,
    pub muted: bool,
    pub last_unmuted_vol: f64,
    pub active_sync: Option<ActiveSync>,
    pub sync_engine: SyncEngine,
    pub hifz: HifzTrainer,
    pub sleep_end_at: Option<Instant>,
    pub sleep_total_secs: f32,
    pub sleep_stop_end_of_surah: bool,
    pub downloads: DownloadManager,
    pub cached_surahs: HashSet<u16>,

    // Filters
    pub reciter_type_filter: &'static str,
    pub reciter_riwaya_filter: String,
    pub reciter_era_filter: &'static str,
    pub reciter_full_only: bool,
    pub bg_category_filter: &'static str,

    // Tafsir & Prayer & Caching
    pub tafsir_surah: u16,
    pub tafsir_ayah: u16,
    pub tafsir_cache: HashMap<u16, HashMap<u16, String>>,
    pub tafsir_failed_surahs: HashSet<u16>,
    pub tafsir_cached_count: u16,
    pub tafsir_batch_progress: Option<(u16, u16)>,
    pub pending_hifz_start: bool,
    pub pending_reader_scroll_ayah: Option<u16>,
    pub pending_khatma_seek_ayah: Option<u16>,
    pub prayer_times: DailyPrayerTimes,
    pub prayer_selected_idx: usize,
    pub prayer_last_refresh: Instant,
    pub autostart_enabled: bool,
    pub available_update: Option<crate::updater::UpdateInfo>,
    pub update_checking: bool,
    pub update_status_msg: Option<String>,

    // Interactive feedback, water wavefield & magnetic physics
    pub pointer_dip: [f32; 2],
    pub smooth_pointer_dip: [f32; 2],
    pub last_ripple_emit_pos: [f32; 2],
    pub last_ripple_emit_at: Instant,
    pub water_ripples: [[f32; 4]; 8],
    pub water_ripple_cursor: usize,
    pub interaction_wake_until: Instant,
    pub mag_springs: HashMap<HitId, MagneticSpring>,
    pub frame_counter: u64,
    pub dragging_slider: Option<HitId>,
    pub pressed_key: Option<String>,
    pub hover_tooltip: Option<(String, [f32; 2])>,
    pub toast_msg: Option<(String, Instant)>,
    pub state_dirty: bool,
    pub last_state_save: Instant,
    pub start_instant: Instant,
    pub bg_needs_reload: bool,
    pub is_friday: bool,

    // Reader glyph hit testing snapshot
    pub reader_click_ayahs: Vec<(f32, f32, f32, f32, u16)>,
    pub reader_cache: Option<crate::ui::reader_view::ReaderLayoutCache>,

    // 3D Vintage Mushaf & Help Guide state
    pub mushaf3d_page: u16,
    pub mushaf3d_flip: SpringF32,
    pub mushaf3d_flip_dir: i8,
    pub mushaf3d_light_mode: u8,
    pub help_tab: u8,
    pub help_scroll_y: f32,
    pub help_max_scroll: f32,

    // Adhkar, Share Card & Hifz Voice Comparison state
    pub adhkar_category: crate::data::adhkar::DhikrCategory,
    pub adhkar_counts: HashMap<&'static str, u8>,
    pub adhkar_scroll_y: f32,
    pub adhkar_max_scroll: f32,
    pub share_card_style: u8,
    pub hifz_recording: bool,
    pub hifz_has_recording: bool,
    pub hifz_playing_rec: bool,

    // Dynamic Island UI state
    pub notch_expanded: bool,
    pub notch_pinned: bool,
    pub notch_page: u8,
    pub notch_hover: bool,
    pub notch_morph: SpringF32,
    pub notch_w_spring: SpringF32,
    pub notch_h_spring: SpringF32,
    pub notch_page_spring: SpringF32,
    pub notch_hover_enter_at: Option<Instant>,
    pub notch_leave_at: Option<Instant>,
    pub notch_external_fs: bool,
}

impl AppUiState {
    pub fn load(data_dir: PathBuf, assets_root: PathBuf) -> Result<Self, String> {
        let mut persisted = read_state(&data_dir).unwrap_or_default();
        if persisted.last_surah < 1 || persisted.last_surah > 114 {
            persisted.last_surah = 1;
        }
        let quran = QuranDataset::load(&assets_root)?;
        let reciters = fallback_reciters();
        let coverflow_list = build_coverflow_list(&reciters);
        let cur_rec_id = persisted.last_reciter_id.clone();
        let cf_idx = coverflow_list
            .iter()
            .position(|r| r.id == cur_rec_id || r.reciter_key == reciters.iter().find(|x| x.id == cur_rec_id).map(|x| x.reciter_key.as_str()).unwrap_or(""))
            .unwrap_or(0);
        let prayer_times = compute_prayer_times_now(&persisted.prayer_city);
        let prayer_selected_idx = prayer_times.next_index;
        let cached_surahs = DownloadManager::list_cached_surahs(
            &data_dir,
            persisted.custom_download_dir.as_deref(),
            &persisted.last_reciter_id,
        );
        let tafsir_cached_count = DownloadManager::count_cached_tafsir(&data_dir);
        let autostart_enabled = crate::audio::downloads::get_windows_autostart();
        let (_, _, _, dow, _, _, _, _, _) = crate::data::prayer::current_utc_ymd_hms();
        let is_friday = dow == 5;

        let mut hifz = HifzTrainer::new();
        hifz.surah = persisted.last_surah;

        Ok(Self {
            data_dir,
            assets_root,
            persisted: persisted.clone(),
            quran,
            reciters,
            view: AppView::Home,
            sidebar_open: false,
            sidebar_tab: SidebarTab::AllSurahs,
            sidebar_anim: SpringF32::new(0.0, 260.0, 26.0),
            active_popover: DockPopover::None,
            active_modal: ActiveModal::None,
            settings_tab: SettingsTab::Themes,
            zen_mode: false,
            zen_hud_until: Instant::now() + Duration::from_secs(4),
            zen_card_w: 0.0,
            zen_card_h: 0.0,
            reader_verse_by_verse: false,
            reader_scroll_y: 0.0,
            reader_max_scroll: 0.0,
            reader_detached: false,
            reader_active_surah: persisted.last_surah,
            sidebar_scroll_y: 0.0,
            sidebar_max_scroll: 0.0,
            khatma_scroll_y: 0.0,
            khatma_max_scroll: 0.0,
            reciters_scroll_y: 0.0,
            reciters_max_scroll: 0.0,
            settings_scroll_y: 0.0,
            settings_max_scroll: 0.0,
            dl_scroll_y: 0.0,
            dl_max_scroll: 0.0,
            surah_picker_scroll_y: 0.0,
            surah_picker_max_scroll: 0.0,
            reciter_styles_scroll_y: 0.0,
            reciter_styles_max_scroll: 0.0,
            tafsir_scroll_y: 0.0,
            tafsir_max_scroll: 0.0,
            playlist_scroll_y: 0.0,
            playlist_max_scroll: 0.0,

            text_focus: TextFocus::None,
            sidebar_query: String::new(),
            sidebar_search_hits: Vec::new(),
            dock_surah_query: String::new(),
            dl_surah_query: String::new(),
            reciter_query: String::new(),
            new_playlist_name: String::new(),
            khatma_custom_days: String::new(),
            khatma_selected_days: persisted.khatma.as_ref().map(|k| k.days).unwrap_or(30),
            khatma_mode_read: false,
            hifz_from_text: "1".into(),
            hifz_to_text: "7".into(),

            coverflow_list,
            coverflow_index: cf_idx,
            coverflow_pos: SpringF32::new(cf_idx as f32, 180.0, 22.0),

            is_playing: false,
            is_buffering: false,
            radio_active: false,
            radio_buffering: false,
            position_secs: persisted.last_position_secs,
            duration_secs: 0.0,
            has_exact_duration: false,
            ab_loop: None,
            muted: false,
            last_unmuted_vol: persisted.volume.max(0.15),
            active_sync: None,
            sync_engine: SyncEngine::new(),
            hifz,
            sleep_end_at: None,
            sleep_total_secs: 0.0,
            sleep_stop_end_of_surah: false,
            downloads: DownloadManager::new(),
            cached_surahs,

            reciter_type_filter: "all",
            reciter_riwaya_filter: "all".into(),
            reciter_era_filter: "all",
            reciter_full_only: false,
            bg_category_filter: "all",

            tafsir_surah: persisted.last_surah,
            tafsir_ayah: 1,
            tafsir_cache: HashMap::new(),
            tafsir_failed_surahs: HashSet::new(),
            tafsir_cached_count,
            tafsir_batch_progress: None,
            pending_hifz_start: false,
            pending_reader_scroll_ayah: None,
            pending_khatma_seek_ayah: None,
            prayer_times,
            prayer_selected_idx,
            prayer_last_refresh: Instant::now(),
            autostart_enabled,
            available_update: None,
            update_checking: false,
            update_status_msg: None,

            pointer_dip: [600.0, 380.0],
            smooth_pointer_dip: [600.0, 380.0],
            last_ripple_emit_pos: [600.0, 380.0],
            last_ripple_emit_at: Instant::now(),
            water_ripples: [[0.0, 0.0, -10.0, 0.0]; 8],
            water_ripple_cursor: 0,
            interaction_wake_until: Instant::now() + Duration::from_millis(900),
            mag_springs: HashMap::with_capacity(48),
            frame_counter: 0,
            dragging_slider: None,
            pressed_key: None,
            hover_tooltip: None,
            toast_msg: None,
            state_dirty: false,
            last_state_save: Instant::now(),
            start_instant: Instant::now(),
            bg_needs_reload: true,
            is_friday,
            reader_click_ayahs: Vec::new(),
            reader_cache: None,

            mushaf3d_page: 1,
            mushaf3d_flip: SpringF32::new(0.0, 210.0, 24.0),
            mushaf3d_flip_dir: 1,
            mushaf3d_light_mode: 0,
            help_tab: 0,
            help_scroll_y: 0.0,
            help_max_scroll: 0.0,

            adhkar_category: crate::data::adhkar::DhikrCategory::Morning,
            adhkar_counts: HashMap::new(),
            adhkar_scroll_y: 0.0,
            adhkar_max_scroll: 0.0,
            share_card_style: 0,
            hifz_recording: false,
            hifz_has_recording: false,
            hifz_playing_rec: false,

            notch_expanded: false,
            notch_pinned: false,
            notch_page: 0,
            notch_hover: false,
            notch_morph: SpringF32::new(0.0, 280.0, 26.0),
            notch_w_spring: SpringF32::new(0.0, 380.0, 26.5),
            notch_h_spring: SpringF32::new(0.0, 300.0, 25.0),
            notch_page_spring: SpringF32::new(0.0, 340.0, 28.0),
            notch_hover_enter_at: None,
            notch_leave_at: None,
            notch_external_fs: false,
        })
    }

    pub fn current_reciter(&self) -> &ReciterEntry {
        if let Some(exact) = self.reciters.iter().find(|r| r.id == self.persisted.last_reciter_id) {
            return exact;
        }
        let prefix = self.persisted.last_reciter_id.split('_').next().unwrap_or("");
        if let Some(r) = self.reciters.iter().find(|r| r.id.starts_with(&format!("{prefix}_"))) {
            return r;
        }
        &self.reciters[0]
    }

    pub fn current_variants(&self) -> Vec<ReciterEntry> {
        let cur = self.current_reciter();
        let key = &cur.reciter_key;
        self.reciters
            .iter()
            .filter(|r| &r.reciter_key == key)
            .cloned()
            .collect()
    }

    pub fn rebuild_coverflow(&mut self) {
        self.coverflow_list = build_coverflow_list(&self.reciters);
        let cur_key = self.current_reciter().reciter_key.clone();
        if let Some(pos) = self.coverflow_list.iter().position(|r| r.reciter_key == cur_key) {
            self.coverflow_index = pos;
            self.coverflow_pos.target = pos as f32;
            self.coverflow_pos.value = pos as f32;
        }
    }

    pub fn set_coverflow_target(&mut self, idx: usize) {
        if self.coverflow_list.is_empty() {
            return;
        }
        let clamped = idx.min(self.coverflow_list.len() - 1);
        self.coverflow_index = clamped;
        self.coverflow_pos.target = clamped as f32;
    }

    pub fn emit_water_ripple(&mut self, x: f32, y: f32, strength: f32) {
        let birth = self.start_instant.elapsed().as_secs_f32();
        let slot = self.water_ripple_cursor % 8;
        self.water_ripples[slot] = [x, y, birth, strength];
        self.water_ripple_cursor = self.water_ripple_cursor.wrapping_add(1);
        let until = Instant::now() + Duration::from_millis(1900);
        if until > self.interaction_wake_until {
            self.interaction_wake_until = until;
        }
    }

    pub fn trigger_press_impulse(&mut self, id: &HitId) {
        if self.persisted.low_ram_mode {
            return;
        }
        let s = self.mag_springs.entry(id.clone()).or_default();
        s.scale = 0.90;
        s.vscale = -0.35;
        s.impulse = 1.0;
        s.v_impulse = 4.2;
        let until = Instant::now() + Duration::from_millis(900);
        if until > self.interaction_wake_until {
            self.interaction_wake_until = until;
        }
    }

    pub fn step_magnetic_springs(&mut self, dt: f32) -> bool {
        step_spring_map(
            &mut self.mag_springs,
            self.frame_counter,
            dt,
            self.persisted.low_ram_mode,
        )
    }

    pub fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast_msg = Some((msg.into(), Instant::now()));
    }

    pub fn active_toast(&self) -> Option<&str> {
        let (msg, at) = self.toast_msg.as_ref()?;
        if at.elapsed().as_secs_f32() < 3.0 {
            Some(msg.as_str())
        } else {
            None
        }
    }

    pub fn mark_dirty(&mut self) {
        self.state_dirty = true;
    }

    pub fn flush_state_if_needed(&mut self, force: bool) {
        if self.state_dirty && (force || self.last_state_save.elapsed().as_secs_f32() >= 1.0) {
            let _ = write_state(&self.data_dir, &self.persisted);
            self.state_dirty = false;
            self.last_state_save = Instant::now();
        }
    }

    pub fn current_khatma_schedule(&self) -> Vec<KhatmaWird> {
        let days = self
            .persisted
            .khatma
            .as_ref()
            .map(|k| k.days)
            .unwrap_or(self.khatma_selected_days);
        build_khatma_schedule(&self.quran.surahs, days)
    }

    pub fn create_khatma_plan(&mut self, days: u16) {
        self.khatma_selected_days = days.clamp(3, 365);
        self.persisted.khatma = Some(KhatmaPlan {
            days: self.khatma_selected_days,
            start_day: today_epoch_day(),
            done_days: Vec::new(),
        });
        self.mark_dirty();
    }

    pub fn toggle_fav_surah(&mut self, surah: u16) {
        if let Some(pos) = self.persisted.favorites.iter().position(|&s| s == surah) {
            self.persisted.favorites.remove(pos);
        } else {
            self.persisted.favorites.push(surah);
        }
        self.mark_dirty();
    }

    pub fn toggle_fav_reciter(&mut self, id: &str) {
        if let Some(pos) = self.persisted.favorite_reciters.iter().position(|x| x == id) {
            self.persisted.favorite_reciters.remove(pos);
        } else {
            self.persisted.favorite_reciters.push(id.to_string());
        }
        self.mark_dirty();
    }

    pub fn create_playlist(&mut self, name: &str) -> bool {
        let clean = name.trim();
        if clean.is_empty() {
            return false;
        }
        let id = format!("pl_{}", today_epoch_day() * 1000 + self.persisted.playlists.len() as i64);
        self.persisted.playlists.push(Playlist {
            id,
            name: clean.to_string(),
            surahs: vec![self.persisted.last_surah],
        });
        self.mark_dirty();
        true
    }

    pub fn is_text_input_focused(&self) -> bool {
        self.text_focus != TextFocus::None
    }

    pub fn push_char_to_focused(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        let norm_digit = match ch {
            '٠'..='٩' => char::from_u32('0' as u32 + (ch as u32 - '٠' as u32)).unwrap_or(ch),
            _ => ch,
        };
        match self.text_focus {
            TextFocus::SidebarSearch => {
                self.sidebar_query.push(ch);
                self.refresh_sidebar_search();
            }
            TextFocus::DockSurahSearch => self.dock_surah_query.push(ch),
            TextFocus::DlSurahSearch => self.dl_surah_query.push(ch),
            TextFocus::ReciterSearch => {
                self.reciter_query.push(ch);
                self.reciters_scroll_y = 0.0;
            }
            TextFocus::NewPlaylistName => self.new_playlist_name.push(ch),
            TextFocus::KhatmaCustomDays if norm_digit.is_ascii_digit() && self.khatma_custom_days.len() < 4 => {
                self.khatma_custom_days.push(norm_digit);
            }
            TextFocus::HifzFromAyah if norm_digit.is_ascii_digit() && self.hifz_from_text.len() < 3 => {
                self.hifz_from_text.push(norm_digit);
            }
            TextFocus::HifzToAyah if norm_digit.is_ascii_digit() && self.hifz_to_text.len() < 3 => {
                self.hifz_to_text.push(norm_digit);
            }
            _ => {}
        }
    }

    pub fn backspace_focused(&mut self) {
        match self.text_focus {
            TextFocus::SidebarSearch => {
                self.sidebar_query.pop();
                self.refresh_sidebar_search();
            }
            TextFocus::DockSurahSearch => { self.dock_surah_query.pop(); }
            TextFocus::DlSurahSearch => { self.dl_surah_query.pop(); }
            TextFocus::ReciterSearch => { self.reciter_query.pop(); self.reciters_scroll_y = 0.0; }
            TextFocus::NewPlaylistName => { self.new_playlist_name.pop(); }
            TextFocus::KhatmaCustomDays => { self.khatma_custom_days.pop(); }
            TextFocus::HifzFromAyah => { self.hifz_from_text.pop(); }
            TextFocus::HifzToAyah => { self.hifz_to_text.pop(); }
            TextFocus::None => {}
        }
    }

    pub fn refresh_sidebar_search(&mut self) {
        self.sidebar_scroll_y = 0.0;
        let q = self.sidebar_query.trim();
        if q.chars().count() >= 2 {
            self.sidebar_search_hits = self.quran.search_ayahs(q, 24);
        } else {
            self.sidebar_search_hits.clear();
        }
    }

    pub fn filter_reciters(&self) -> Vec<&ReciterEntry> {
        let q = normalize_reciter_search(&self.reciter_query);
        let q_lower = self.reciter_query.trim().to_ascii_lowercase();
        let has_q = !q.is_empty();
        self.reciters
            .iter()
            .filter(|r| {
                if self.reciter_full_only && r.surahs.len() < 114 {
                    return false;
                }
                if self.reciter_riwaya_filter != "all" && r.riwaya != self.reciter_riwaya_filter {
                    return false;
                }
                if self.reciter_era_filter != "all" && r.era != self.reciter_era_filter {
                    return false;
                }
                match self.reciter_type_filter {
                    "word_sync" => { if r.quran_com_id.is_none() { return false; } }
                    "sync" => { if r.quran_com_id.is_none() && r.timing_id.is_none() { return false; } }
                    "fav" => { if !self.persisted.favorite_reciters.contains(&r.id) { return false; } }
                    "murattal" | "mujawwad" | "muallim" | "taraweeh" | "special" => {
                        if r.reading_type != self.reciter_type_filter { return false; }
                    }
                    _ => {}
                }
                if has_q {
                    let nr = normalize_reciter_search(&r.name);
                    let ns = normalize_reciter_search(&r.style);
                    let n_rw = normalize_reciter_search(&r.riwaya);
                    return nr.contains(&q)
                        || ns.contains(&q)
                        || n_rw.contains(&q)
                        || r.name.to_ascii_lowercase().contains(&q_lower);
                }
                true
            })
            .collect()
    }
}

pub fn bookmark_color_rgba(key: &str) -> [f32; 4] {
    match key {
        "emerald" => [0.20, 0.83, 0.60, 0.94],
        "sapphire" => [0.34, 0.72, 0.98, 0.94],
        "crimson" => [0.88, 0.28, 0.34, 0.94],
        _ => [0.95, 0.78, 0.34, 0.94],
    }
}

pub fn build_coverflow_list(reciters: &[ReciterEntry]) -> Vec<ReciterEntry> {
    let mut seen_keys = HashSet::new();
    let mut unique = Vec::new();
    // Prioritize reciters with portraits / curated featured reciters first, then all remaining unique reciters
    for r in reciters {
        if r.reading_type == "murattal" && seen_keys.insert(r.reciter_key.clone()) {
            unique.push(r.clone());
        }
    }
    for r in reciters {
        if seen_keys.insert(r.reciter_key.clone()) {
            unique.push(r.clone());
        }
    }
    unique
}

pub fn repeat_mode_visuals(
    mode: &str,
    theme: &crate::ui::theme::ThemePalette,
) -> (crate::ui::icons::IconKind, bool, [f32; 4], [f32; 4], &'static str) {
    match mode {
        "repeat_one" => (
            crate::ui::icons::IconKind::RepeatOne,
            true,
            [theme.gold[0], theme.gold[1], theme.gold[2], 0.28],
            theme.gold,
            "وضع التكرار: تكرار السورة الحالية (١) — اضغط للتبديل",
        ),
        "stop_end" => (
            crate::ui::icons::IconKind::RepeatOff,
            false,
            theme.pill_fill,
            theme.text_secondary,
            "وضع التكرار: إيقاف عند نهاية السورة — اضغط للتبديل",
        ),
        _ => (
            crate::ui::icons::IconKind::Repeat,
            true,
            [theme.accent[0], theme.accent[1], theme.accent[2], 0.24],
            theme.accent,
            "وضع التكرار: تتابع السور تلقائيًا — اضغط للتبديل",
        ),
    }
}

pub fn format_mm_ss(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".into();
    }
    let total = secs.floor() as u64;
    let m = total / 60;
    let s = total % 60;
    format!("{m}:{s:02}")
}

pub fn step_spring_map(
    map: &mut HashMap<HitId, MagneticSpring>,
    frame_counter: u64,
    dt: f32,
    low_ram: bool,
) -> bool {
    if low_ram {
        if !map.is_empty() {
            map.clear();
        }
        return false;
    }
    let dt = dt.clamp(0.001, 0.033);
    map.retain(|_, s| frame_counter.saturating_sub(s.seen_frame) <= 4);

    let k_pos = 230.0f32;
    let d_pos = 18.0f32;
    let k_scl = 270.0f32;
    let d_scl = 18.5f32;
    let k_imp = 185.0f32;
    let d_imp = 14.5f32;
    let glow_alpha = (dt * 14.0).clamp(0.0, 1.0);
    let hover_alpha = (dt * 16.0).clamp(0.0, 1.0);
    let mut any_moving = false;

    for s in map.values_mut() {
        let ax = (s.target_tx - s.tx) * k_pos - s.vtx * d_pos;
        s.vtx += ax * dt;
        s.tx += s.vtx * dt;

        let ay = (s.target_ty - s.ty) * k_pos - s.vty * d_pos;
        s.vty += ay * dt;
        s.ty += s.vty * dt;

        let asc = (s.target_scale - s.scale) * k_scl - s.vscale * d_scl;
        s.vscale += asc * dt;
        s.scale += s.vscale * dt;

        s.glow += (s.target_glow - s.glow) * glow_alpha;
        s.anim_hover += (s.target_glow - s.anim_hover) * hover_alpha;

        let a_imp = -s.impulse * k_imp - s.v_impulse * d_imp;
        s.v_impulse += a_imp * dt;
        s.impulse += s.v_impulse * dt;

        if s.target_glow > 0.20 {
            any_moving = true;
        }

        if (s.target_tx - s.tx).abs() > 0.03
            || (s.target_ty - s.ty).abs() > 0.03
            || (s.target_scale - s.scale).abs() > 0.002
            || (s.target_glow - s.glow).abs() > 0.01
            || (s.target_glow - s.anim_hover).abs() > 0.01
            || s.impulse.abs() > 0.01
            || s.v_impulse.abs() > 0.03
            || s.vtx.abs() > 0.05
            || s.vty.abs() > 0.05
            || s.vscale.abs() > 0.01
        {
            any_moving = true;
        } else {
            s.tx = s.target_tx;
            s.ty = s.target_ty;
            s.scale = s.target_scale;
            s.glow = s.target_glow;
            s.anim_hover = s.target_glow;
            s.vtx = 0.0;
            s.vty = 0.0;
            s.vscale = 0.0;
            s.impulse = 0.0;
            s.v_impulse = 0.0;
        }
    }
    any_moving
}
