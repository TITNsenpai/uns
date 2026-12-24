/**
 * Uns (أُنس) - Unified Application Orchestrator
 * Combines 244-reciter catalog, word-level & ayah-level sync, Tafsir Al-Muyassar,
 * Khatma planner, Hifz trainer, custom playlists, ambient mixer, Zen focus mode,
 * and reactive Liquid Glass visualizer.
 */

import { AmbientMixer, AMBIENT_TRACKS } from "./ambient.js";
import { QuranAudioPlayer, formatTime } from "./audio_player.js";
import { initDragArrange, resetAllCustomPositions } from "./drag_arrange.js";
import { sfx } from "./sfx.js";
import {
  BACKGROUND_CATEGORIES,
  BUILTIN_BACKGROUNDS,
  applyBackground,
  applyVisualPreferences,
  getBackgroundsByCategory,
  resolveBackgroundUrl,
  startAutoRotateBackground,
  stopAutoRotateBackground,
  uploadCustomBackground,
} from "./backgrounds.js";
import { HifzTrainer } from "./hifz.js";
import { buildKhatmaSchedule, formatWirdSummary, todayEpochDay } from "./khatma.js";
import {
  PRAYER_CITIES,
  computePrayerTimesForCity,
  formatCountdownAr,
  formatMinutes12hAr,
} from "./prayer_times.js";
import { initLiquidGlassEngine } from "./liquid_glass.js";
import { getWebGLGlassEngine } from "./webgl_glass.js";
import { initInteractiveGlassPhysics } from "./interactive_physics.js";
import {
  formatAyahText,
  formatRevelationType,
  getSurahByNumber,
  loadQuranData,
  normalizeArabic,
  searchAyahs,
  toArabicDigits,
  tokenizeAyahWords,
} from "./quran_data.js";
import { getReciterProfile } from "./reciter_bios.js";
import * as recitersMod from "./reciters.js";
import {
  getAllReciters,
  getReciterById,
  getReciterVariants,
  getVariantShortLabel,
  loadFullRecitersCatalog,
  resolveQaSurahsForReciter,
} from "./reciters.js";
import { CairoQuranRadio } from "./radio.js";
import {
  createPlaylist,
  deletePlaylist,
  getState,
  initState,
  toggleBookmark,
  toggleFavoriteReciter,
  toggleFavoriteSurah,
  toggleSurahInPlaylist,
  updateState,
} from "./state.js";
import { ReactiveAudioVisualizer } from "./visualizer.js";
import { Mushaf3DController } from "./mushaf3d.js";
import { detectDeviceClass, focusFirstInTvScope, getLockedAppTarget, initTvAndMobileSupport } from "./tv_remote.js";
import {
  APP_VERSION,
  checkForAppUpdate,
  clearDismissedUpdate,
  dismissUpdateVersion,
  isUpdateDismissed,
} from "./updater.js";

const invoke = window.__TAURI__?.core?.invoke;
const SLEEP_OPTIONS = [0, 15, 30, 45, 60];
const REPEAT_CYCLE = ["auto_next", "surah", "none"];
const SPEED_OPTIONS = [0.75, 1.0, 1.25];

let surahs = [];
let activeTab = "all";
let searchQuery = "";
let verseMode = false;
let sleepIndex = 0;
let speedIndex = 1;
let toastTimer = null;
let player = null;
let radio = null;
let visualizer = null;
let hifz = null;

let reciterSearchQuery = "";
let reciterFilter = "all";
let reciterRiwaya = "all";
let reciterEra = "all";
let reciterFullOnly = false;
let bgCategoryFilter = "all";
let readerSurah = 1;
let activeDockPopover = null;
let dockSurahQuery = "";
let dlSurahQuery = "";
let activePlaylistQueue = null;
let lastActiveAyah = null;
let lastActiveWord = null;
let ayahElementsMap = new Map();
let tafsirCache = new Map();
let activeTafsirTarget = null;

const ambient = new AmbientMixer();
const els = {};

function cacheElements() {
  const ids = [
    "app-shell",
    "tab-all-surahs",
    "tab-favorites",
    "tab-playlists",
    "surah-search",
    "surah-list",
    "toggle-sidebar-btn",
    "mode-home-btn",
    "mode-reader-btn",
    "mode-mushaf3d-btn",
    "mushaf3d-panel",
    "mode-khatma-btn",
    "mode-hifz-btn",
    "stage-view-title",
    "radio-toggle-btn",
    "open-reciters-btn",
    "topbar-reciter-avatar",
    "topbar-reciter-name",
    "open-settings-btn",
    "zen-mode-btn",
    "home-panel",
    "home-hero-title",
    "home-hero-sub",
    "reciter-bio-carousel",
    "bio-prev-btn",
    "bio-next-btn",
    "friday-kahf-banner",
    "friday-listen-btn",
    "friday-read-btn",
    "home-mixes-grid",
    "home-quick-tracks",
    "reader-panel",
    "reader-return-btn",
    "khatma-panel",
    "hifz-panel",
    "hifz-mark-mem-btn",
    "hifz-download-surah-btn",
    "hifz-mastery-bar",
    "reader-surah-title",
    "reader-surah-meta",
    "sync-status-pill",
    "add-to-playlist-btn",
    "toggle-view-mode-btn",
    "view-mode-label",
    "font-dec-btn",
    "font-inc-btn",
    "reader-fav-btn",
    "reader-scroll",
    "bismillah-banner",
    "ayahs-flow",
    "reader-prev-btn",
    "reader-next-btn",
    "khatma-days-select",
    "khatma-custom-days",
    "khatma-mode-select",
    "khatma-start-btn",
    "khatma-progress-meta",
    "khatma-content",
    "hifz-surah-select",
    "hifz-from-input",
    "hifz-to-input",
    "hifz-repeat-select",
    "hifz-pause-select",
    "hifz-start-btn",
    "hifz-stop-btn",
    "hifz-hide-btn",
    "hifz-status-badge",
    "hifz-ayah-preview",
    "ayah-subtitle-bar",
    "player-card",
    "audio-visualizer-canvas",
    "surah-art-badge",
    "player-reciter-avatar",
    "player-surah-num",
    "player-surah-btn",
    "player-surah-name",
    "audio-visualizer",
    "player-reciter-btn",
    "player-reciter-name",
    "reciter-style-trigger-btn",
    "reciter-style-trigger-label",
    "reciter-styles-popover",
    "reciter-styles-bar",
    "surah-picker-popover",
    "dock-surah-search",
    "dock-surah-grid",
    "ambient-popover-btn",
    "ambient-popover",
    "ambient-cards-grid",
    "ambient-stop-all-btn",
    "sleep-timer-btn",
    "sleep-timer-label",
    "sleep-popover",
    "sleep-status-sub",
    "sleep-end-surah-btn",
    "speed-btn",
    "speed-label",
    "cache-audio-btn",
    "cache-audio-label",
    "cache-progress-badge",
    "download-popover",
    "dl-open-dir-btn",
    "dl-pick-dir-btn",
    "dl-dir-path-pill",
    "dl-current-box",
    "dl-surah-search",
    "dl-surah-list",
    "repeat-btn",
    "prev-surah-btn",
    "seek-back-btn",
    "play-pause-btn",
    "play-icon",
    "pause-icon",
    "seek-fwd-btn",
    "next-surah-btn",
    "time-elapsed",
    "time-remaining",
    "seek-slider",
    "mute-btn",
    "volume-slider",
    "reciter-modal",
    "reciter-modal-title",
    "close-reciters-btn",
    "reciter-search",
    "reciter-filters",
    "riwaya-filter",
    "era-filters",
    "reciter-full-only-btn",
    "current-reciter-variants",
    "reciter-list",
    "settings-modal",
    "close-settings-btn",
    "bg-category-filters",
    "bg-grid",
    "custom-bg-input",
    "setting-auto-rotate-toggle",
    "setting-auto-rotate-interval",
    "setting-glass-slider",
    "setting-glass-val",
    "setting-bg-slider",
    "setting-bg-val",
    "setting-font-slider",
    "setting-font-val",
    "setting-subtitle-toggle",
    "setting-download-dir-text",
    "setting-pick-dir-btn",
    "setting-open-dir-btn",
    "setting-reset-dir-btn",
    "setting-tafsir-status",
    "setting-download-tafsir-btn",
    "setting-sfx-toggle",
    "setting-sfx-volume-slider",
    "setting-sfx-volume-val",
    "setting-reset-layout-btn",
    "setting-notch-toggle",
    "setting-notch-autohide-toggle",
    "setting-lock-media-toggle",
    "open-ambient-lock-btn",
    "setting-breathing-toggle",
    "setting-progress-ring-toggle",
    "setting-zen-sync-toggle",
    "setting-sync-earlier-btn",
    "setting-sync-offset-slider",
    "setting-sync-offset-val",
    "setting-sync-later-btn",
    "setting-sync-reset-btn",
    "bg-media-filters",
    "theme-swatches-grid",
    "zen-sync-toolbar",
    "zen-sync-earlier-btn",
    "zen-sync-offset-label",
    "zen-sync-later-btn",
    "ayah-progress-strip-fill",
    "ambient-lock-screen",
    "ambient-lock-clock",
    "ambient-lock-date",
    "ambient-lock-ayah",
    "ambient-lock-meta",
    "ambient-lock-prev-btn",
    "ambient-lock-play-btn",
    "ambient-lock-next-btn",
    "close-ambient-lock-btn",
    "setting-autostart-toggle",
    "setting-low-ram-toggle",
    "tafsir-modal",
    "tafsir-modal-title",
    "close-tafsir-btn",
    "tafsir-ayah-text",
    "tafsir-body",
    "tafsir-play-from-btn",
    "tafsir-bookmark-btn",
    "playlist-modal",
    "close-playlist-btn",
    "new-playlist-input",
    "create-playlist-btn",
    "playlist-modal-list",
    "mode-prayer-btn",
    "open-help-btn",
    "help-modal",
    "close-help-btn",
    "prayer-next-pill",
    "prayer-next-label",
    "prayer-panel",
    "prayer-date-meta",
    "prayer-city-select",
    "prayer-live-clock",
    "prayer-wheel-ring",
    "prayer-wheel-label",
    "prayer-wheel-time",
    "prayer-wheel-delta",
    "prayer-wheel-note",
    "prayer-quick-strip",
    "bio-coverflow-dots",
    "bio-coverflow-counter",
    "phone-view-title",
    "phone-topbar-avatar",
    "phone-search-btn",
    "phone-reciters-btn",
    "phone-settings-btn",
    "phone-variant-strip",
    "phone-continue-card",
    "phone-continue-title",
    "phone-continue-sub",
    "phone-radio-card",
    "phone-mini-player",
    "phone-mini-progress-fill",
    "phone-mini-open-btn",
    "phone-mini-avatar",
    "phone-mini-surah",
    "phone-mini-reciter",
    "phone-mini-play-btn",
    "phone-mini-play-icon",
    "phone-mini-pause-icon",
    "phone-mini-next-btn",
    "phone-now-playing-sheet",
    "phone-np-close-btn",
    "phone-np-sync-pill",
    "phone-np-fav-btn",
    "phone-np-avatar",
    "phone-np-surah",
    "phone-np-reciter-btn",
    "phone-np-reciter",
    "phone-np-variants",
    "phone-np-ayah-box",
    "phone-np-seek",
    "phone-np-elapsed",
    "phone-np-remaining",
    "phone-np-repeat",
    "phone-np-prev",
    "phone-np-back10",
    "phone-np-play",
    "phone-np-play-icon",
    "phone-np-pause-icon",
    "phone-np-fwd10",
    "phone-np-next",
    "phone-act-sleep",
    "phone-act-ambient",
    "phone-act-speed",
    "phone-act-speed-label",
    "phone-act-sync",
    "phone-act-radio",
    "phone-act-download",
    "phone-act-tafsir",
    "phone-act-zen",
    "phone-more-sheet",
    "close-phone-more-btn",
    "reader-index-toggle-btn",
    "mode-tv-now-btn",
    "tv-hero-avatar",
    "tv-hero-surah",
    "tv-hero-reciter",
    "tv-hero-play-btn",
    "tv-hero-stage-btn",
    "tv-hero-radio-btn",
    "tv-hero-all-reciters-btn",
    "tv-reciters-shelf",
    "tv-surahs-shelf",
    "tv-now-playing-view",
    "tv-np-avatar",
    "tv-np-sync-pill",
    "tv-np-surah",
    "tv-np-reciter",
    "tv-np-style",
    "tv-np-ayah-prev",
    "tv-np-ayah-current",
    "tv-np-ayah-next",
    "tv-np-time-elapsed",
    "tv-np-progress-fill",
    "tv-np-time-remaining",
    "tv-np-prev-btn",
    "tv-np-back10-btn",
    "tv-np-play-btn",
    "tv-np-fwd10-btn",
    "tv-np-next-btn",
    "tv-np-repeat-btn",
    "tv-np-speed-btn",
    "tv-np-sync-dec",
    "tv-np-sync-val",
    "tv-np-sync-inc",
    "tv-np-vol-dec",
    "tv-np-vol-val",
    "tv-np-vol-inc",
    "tv-np-sleep-btn",
    "tv-np-radio-btn",
    "tv-np-zen-btn",
    "toast",
  ];
  for (const id of ids) {
    els[id] = document.getElementById(id);
  }
}

function showToast(message) {
  if (!els.toast) return;
  els.toast.textContent = message;
  els.toast.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => els.toast.classList.add("hidden"), 2800);
}

let mushaf3d = null;

const STAGE_TITLES = {
  home: "الرئيسية — تلاوةٌ وتدبّر",
  reader: "المصحف الشريف",
  mushaf3d: "المصحف العتيق ثلاثي الأبعاد (3D)",
  khatma: "خطة الختمة اليومية",
  hifz: "مُدرّب الحفظ والمراجعة",
  prayer: "ساعة مواعيد الصلوات",
  "tv-now": "الاستماع الآن",
};

const PHONE_VIEW_TITLES = {
  home: "الرئيسية",
  reader: "المصحف",
  mushaf3d: "المصحف الشريف",
  khatma: "خطة الختمة",
  hifz: "مُدرّب الحفظ",
  prayer: "مواقيت الصلاة",
};

let stickyFullscreenAyah = 1;
let lastRenderedFsKey = "";
let lastRenderedFsAyahKey = "";
let activeWorkspaceMode = "home";

function getPlayerEstimatedAyah(surah, posSecs) {
  if (!surah?.ayahs?.length || !player?.getEstimatedPosition) return null;
  return player.getEstimatedPosition(surah.ayahs, posSecs, surah.n);
}

function getSyncModeLabel(mode) {
  if (mode === "word") return "تزامن كلمة بكلمة";
  if (mode === "ayah") return "تتبع الآيات";
  if (mode === "vad") return "تتبع صوتي ذكي";
  if (mode === "estimated") return "تتبع تقديري";
  return "";
}

function resetSyncHighlightState() {
  lastActiveAyah = null;
  lastActiveWord = null;
  stickyFullscreenAyah = 1;
  lastRenderedFsKey = "";
  lastRenderedFsAyahKey = "";
  els["ayahs-flow"]?.classList.remove("has-active-sync");
  if (els["app-shell"]?.classList.contains("zen-mode")) {
    updateFullscreenAyahDisplay(1, null);
  }
}

let fsMorphCancel = null;

function pumpWebGLDuringMorph(ms = 490) {
  if (fsMorphCancel) fsMorphCancel();
  const gl = getWebGLGlassEngine?.();
  if (!gl) return;
  gl.bumpActivity?.(ms + 120);
  const start = performance.now();
  let active = true;
  fsMorphCancel = () => {
    active = false;
  };
  const step = () => {
    if (!active) return;
    gl.invalidateLenses?.();
    if (performance.now() - start < ms) {
      requestAnimationFrame(step);
    }
  };
  requestAnimationFrame(step);
}

function updateFullscreenAyahDisplay(ayahNum = lastActiveAyah, wordNum = lastActiveWord) {
  const card = document.getElementById("fullscreen-ayah-card");
  const metaEl = document.getElementById("fullscreen-ayah-meta");
  const textEl = document.getElementById("fullscreen-ayah-text");
  if (!card || !metaEl || !textEl) return;

  const surah = getSurahByNumber(getState().last_surah);
  if (!surah) return;
  if (ayahNum === 0) {
    const fsZeroKey = `${surah.n}:0`;
    if (fsZeroKey === lastRenderedFsKey) return;
    lastRenderedFsKey = fsZeroKey;
    lastRenderedFsAyahKey = fsZeroKey;
    metaEl.textContent = `${surah.name} • الاستعاذة والبسملة`;
    textEl.textContent = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
    card.classList.remove("len-medium", "len-long");
    card.classList.add("len-short");
    return;
  }
  if (ayahNum) stickyFullscreenAyah = ayahNum;
  const targetAyahNum = ayahNum || stickyFullscreenAyah || 1;
  const ayahObj = surah.ayahs.find((a) => a.n === targetAyahNum) || surah.ayahs[0];
  if (!ayahObj) return;

  const ayahKey = `${surah.n}:${ayahObj.n}`;
  const fsKey = `${ayahKey}:${wordNum ?? ""}`;
  if (fsKey === lastRenderedFsKey) return;
  lastRenderedFsKey = fsKey;

  if (ayahKey === lastRenderedFsAyahKey && textEl.childElementCount > 0) {
    let activeSpan = null;
    textEl.querySelectorAll(".ayah-word[data-word]").forEach((span) => {
      const isMatch = Number(span.dataset.word) === wordNum;
      span.classList.toggle("is-active-word", isMatch);
      if (isMatch) activeSpan = span;
    });
    if (activeSpan && card.scrollHeight > card.clientHeight + 4) {
      activeSpan.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
    return;
  }
  const hadPrevious = Boolean(lastRenderedFsAyahKey);
  lastRenderedFsAyahKey = ayahKey;

  // Snapshot current card dimensions before replacing ayah so we morph width/height like liquid water
  const prevRect = hadPrevious ? card.getBoundingClientRect() : null;
  const prevW = prevRect && prevRect.width > 40 ? prevRect.width : 0;
  const prevH = prevRect && prevRect.height > 30 ? prevRect.height : 0;

  metaEl.textContent = `${surah.name} • آية ${toArabicDigits(ayahObj.n)}`;

  const formatted = formatAyahText(surah.n, ayahObj);
  const fullLen = formatted.length;
  card.classList.remove("len-short", "len-medium", "len-long");
  card.classList.add(fullLen <= 58 ? "len-short" : fullLen <= 145 ? "len-medium" : "len-long");

  const tokens = tokenizeAyahWords(formatted);
  const frag = document.createDocumentFragment();
  tokens.forEach((tok, idx) => {
    const span = document.createElement("span");
    if (tok.wordIndex !== null) {
      span.className = `ayah-word${tok.wordIndex === wordNum ? " is-active-word" : ""}`;
      span.dataset.word = String(tok.wordIndex);
    }
    span.textContent = idx < tokens.length - 1 ? `${tok.text} ` : tok.text;
    frag.appendChild(span);
  });
  const marker = document.createElement("span");
  marker.className = "ayah-marker";
  marker.textContent = ` ﴿${toArabicDigits(ayahObj.n)}﴾`;
  frag.appendChild(marker);

  // Temporarily measure target natural dimensions cleanly without animating intermediate jumps
  const prevTransition = card.style.transition;
  card.style.transition = "none";
  card.style.width = "";
  card.style.height = "";
  textEl.replaceChildren(frag);
  card.scrollTop = 0;

  const targetRect = card.getBoundingClientRect();
  if (prevW > 0 && prevH > 0 && targetRect.width > 40 && (Math.abs(targetRect.width - prevW) > 3 || Math.abs(targetRect.height - prevH) > 3)) {
    card.style.width = `${prevW.toFixed(1)}px`;
    card.style.height = `${prevH.toFixed(1)}px`;
    card.classList.add("is-text-fading");
    void card.offsetWidth;
    card.style.transition = prevTransition || "";
    requestAnimationFrame(() => {
      card.style.width = `${targetRect.width.toFixed(1)}px`;
      card.style.height = `${targetRect.height.toFixed(1)}px`;
      card.classList.remove("is-text-fading");
      pumpWebGLDuringMorph(480);
    });
    clearTimeout(card._morphResetTimer);
    card._morphResetTimer = setTimeout(() => {
      card.style.width = "";
      card.style.height = "";
      getWebGLGlassEngine?.()?.invalidateLenses?.();
    }, 490);
  } else {
    card.style.transition = prevTransition || "";
    getWebGLGlassEngine?.()?.invalidateLenses?.();
  }
}

function setZenMode(active) {
  const isZen = Boolean(active);
  const currentlyZen = els["app-shell"]?.classList.contains("zen-mode");
  if (currentlyZen !== isZen) {
    if (isZen) sfx.open();
    else sfx.close();
  }
  els["app-shell"]?.classList.toggle("zen-mode", isZen);
  els["zen-mode-btn"]?.classList.toggle("active", isZen);

  const stage = document.getElementById("fullscreen-ayah-stage");
  if (stage) {
    stage.classList.toggle("hidden", !isZen);
  }
  if (isZen) {
    lastRenderedFsKey = "";
    lastRenderedFsAyahKey = "";
    if (player && player.getSyncMode() === "none" && player.audio?.duration > 0 && !radio?.active) {
      const surah = getSurahByNumber(getState().last_surah);
      const est = getPlayerEstimatedAyah(surah, player.audio.currentTime || 0);
      updateFullscreenAyahDisplay(est?.ayahNum || lastActiveAyah, null);
    } else {
      player?.emitSyncPosition?.();
      updateFullscreenAyahDisplay();
    }
  }

  if (invoke) {
    invoke("set_window_fullscreen", { fullscreen: isZen }).catch(() => {});
    const notchVisible = !isZen && (getState().notch_enabled !== false);
    invoke("set_notch_visible", { visible: notchVisible, zen: isZen }).catch(() => {});
  } else if (isZen && !document.fullscreenElement) {
    document.documentElement.requestFullscreen?.().catch(() => {});
  } else if (!isZen && document.fullscreenElement) {
    document.exitFullscreen?.().catch(() => {});
  }
}

function switchWorkspaceMode(mode) {
  if (els["app-shell"]?.classList.contains("zen-mode")) {
    setZenMode(false);
  }
  activeWorkspaceMode = mode;
  document.body.dataset.activeView = mode;
  if (els["app-shell"]) {
    els["app-shell"].dataset.activeView = mode;
  }
  els["mode-home-btn"]?.classList.toggle("active", mode === "home");
  els["mode-reader-btn"]?.classList.toggle("active", mode === "reader");
  els["mode-mushaf3d-btn"]?.classList.toggle("active", mode === "mushaf3d");
  els["mode-tv-now-btn"]?.classList.toggle("active", mode === "tv-now");
  els["mode-khatma-btn"]?.classList.toggle("active", mode === "khatma");
  els["mode-hifz-btn"]?.classList.toggle("active", mode === "hifz");
  els["mode-prayer-btn"]?.classList.toggle("active", mode === "prayer");

  document.querySelectorAll("[data-mob-view]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.mobView === mode);
  });

  els["home-panel"]?.classList.toggle("hidden", mode !== "home");
  els["reader-panel"]?.classList.toggle("hidden", mode !== "reader");
  els["mushaf3d-panel"]?.classList.toggle("hidden", mode !== "mushaf3d");
  els["tv-now-playing-view"]?.classList.toggle("hidden", mode !== "tv-now");
  els["khatma-panel"]?.classList.toggle("hidden", mode !== "khatma");
  els["hifz-panel"]?.classList.toggle("hidden", mode !== "hifz");
  els["prayer-panel"]?.classList.toggle("hidden", mode !== "prayer");

  if (els["stage-view-title"]) {
    els["stage-view-title"].textContent = STAGE_TITLES[mode] || "أُنس";
  }
  if (els["phone-view-title"]) {
    if (mode === "reader") {
      const sObj = getSurahByNumber(readerSurah || getState().last_surah);
      els["phone-view-title"].textContent = sObj?.name || PHONE_VIEW_TITLES.reader;
    } else {
      els["phone-view-title"].textContent = PHONE_VIEW_TITLES[mode] || "أُنس";
    }
  }

  // On Tablet portrait (<840px) or Phone, keep sidebar drawer closed when switching views
  if (document.documentElement.dataset.deviceClass === "tablet" && window.innerWidth >= 840 && mode === "reader") {
    renderSidebar();
  }

  if (mode === "home") renderHomePanel();
  if (mode === "reader") {
    renderReader();
  } else {
    ayahElementsMap.clear();
    els["ayahs-flow"]?.replaceChildren();
  }
  if (mode === "mushaf3d") {
    mushaf3d?.renderSpread?.();
    mushaf3d?.highlightActiveAyah?.(getState().last_surah, lastActiveAyah);
  }
  if (mode === "tv-now") {
    renderTvNowPlaying();
    focusFirstInTvScope();
  }
  if (mode === "khatma") renderKhatmaPanel();
  if (mode === "hifz") renderHifzPanel();
  if (mode === "prayer") renderPrayerWheelPanel();
}

let selectedPrayerIndex = null;

function formatPrayerDeltaText(prayer, nowMins, nextIdx, idx) {
  if (idx === nextIdx) {
    const diff = prayer.minutes > nowMins ? prayer.minutes - nowMins : 1440 - nowMins + prayer.minutes;
    return `الصلاة القادمة بعد ${formatCountdownAr(Math.round(diff))}`;
  }
  if (prayer.minutes <= nowMins) {
    return `انقضت منذ ${formatCountdownAr(Math.round(nowMins - prayer.minutes))}`;
  }
  return `متبقي ${formatCountdownAr(Math.round(prayer.minutes - nowMins))}`;
}

function updateTopbarPrayerPill() {
  const data = computePrayerTimesForCity(getState().prayer_city || "cairo");
  if (els["prayer-next-label"] && data.nextPrayer) {
    els["prayer-next-label"].textContent = `${data.nextPrayer.label} • ${formatCountdownAr(data.remainingMins)}`;
  }
  if (!els["prayer-panel"]?.classList.contains("hidden")) {
    renderPrayerWheelPanel();
  }
}

function renderPrayerWheelPanel() {
  const citySelect = els["prayer-city-select"];
  if (!citySelect) return;
  const savedCity = getState().prayer_city || "cairo";
  if (citySelect.options.length === 0) {
    for (const c of PRAYER_CITIES) {
      const opt = document.createElement("option");
      opt.value = c.id;
      opt.textContent = c.name;
      citySelect.appendChild(opt);
    }
  }
  citySelect.value = savedCity;

  const data = computePrayerTimesForCity(savedCity);
  if (selectedPrayerIndex === null || selectedPrayerIndex < 0 || selectedPrayerIndex >= data.items.length) {
    selectedPrayerIndex = data.nextIndex;
  }

  if (els["prayer-date-meta"]) {
    try {
      const hijri = new Intl.DateTimeFormat("ar-EG-u-ca-islamic", {
        weekday: "long",
        day: "numeric",
        month: "long",
        year: "numeric",
      }).format(new Date());
      els["prayer-date-meta"].textContent = `${data.city.name} • ${hijri}`;
    } catch {
      els["prayer-date-meta"].textContent = data.city.name;
    }
  }
  if (els["prayer-live-clock"]) {
    els["prayer-live-clock"].textContent = formatMinutes12hAr(data.nowMins);
  }

  const WHEEL_STEP = 27;
  const ring = els["prayer-wheel-ring"];
  if (ring) {
    ring.style.setProperty("--wheel-deg", `${-(selectedPrayerIndex * WHEEL_STEP)}deg`);
    const nodes = document.createDocumentFragment();
    data.items.forEach((item, idx) => {
      const node = document.createElement("div");
      node.className = `prayer-wheel-node${idx === selectedPrayerIndex ? " active" : ""}${idx === data.nextIndex ? " is-next" : ""}`;
      node.style.setProperty("--node-deg", `${idx * WHEEL_STEP}deg`);
      node.innerHTML = `
        <button type="button" class="prayer-wheel-node-btn" aria-label="${item.label} ${item.formatted}">
          <span class="prayer-wheel-node-name">${item.label}</span>
          <span class="prayer-wheel-node-time">${item.formatted}</span>
          <span class="prayer-wheel-dot"></span>
        </button>
      `;
      node.querySelector("button").addEventListener("click", () => {
        selectedPrayerIndex = idx;
        renderPrayerWheelPanel();
      });
      nodes.appendChild(node);
    });
    ring.replaceChildren(nodes);
  }

  const activeItem = data.items[selectedPrayerIndex] || data.nextPrayer;
  if (els["prayer-wheel-label"]) els["prayer-wheel-label"].textContent = activeItem.label;
  if (els["prayer-wheel-time"]) els["prayer-wheel-time"].textContent = activeItem.formatted;
  if (els["prayer-wheel-delta"]) {
    els["prayer-wheel-delta"].textContent = formatPrayerDeltaText(activeItem, data.nowMins, data.nextIndex, selectedPrayerIndex);
  }
  if (els["prayer-wheel-note"]) els["prayer-wheel-note"].textContent = activeItem.shortNote;

  if (els["prayer-quick-strip"]) {
    const strip = document.createDocumentFragment();
    data.items.forEach((item, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `glass-pill prayer-strip-pill${idx === selectedPrayerIndex ? " active" : ""}${idx === data.nextIndex ? " is-next-prayer" : ""}`;
      btn.innerHTML = `<strong>${item.label}</strong><span>${item.formatted}</span>`;
      btn.addEventListener("click", () => {
        selectedPrayerIndex = idx;
        renderPrayerWheelPanel();
      });
      strip.appendChild(btn);
    });
    els["prayer-quick-strip"].replaceChildren(strip);
  }
}

const PRESET_PLAYLISTS = [
  { id: "preset_sleep", name: "قبل النوم", badge: "طمأنينة وسكينة", desc: "تلاوات هادئة مستحبة قبل النوم", surahs: [67, 32, 56, 36, 112, 113, 114] },
  { id: "preset_study", name: "للمذاكرة والتركيز", badge: "ترتيل متصل", desc: "سور متصلة تساعد على الصفاء والتركيز", surahs: [18, 19, 12, 55, 56, 67, 36, 20] },
  { id: "preset_ruqya", name: "الرقية الشرعية", badge: "حصن المسلم", desc: "الفاتحة والبقرة والمعوذات", surahs: [1, 2, 112, 113, 114] },
  { id: "preset_short", name: "قصار السور", badge: "جزء عمّ (٣٧ سورة)", desc: "من النبأ للناس — مناسبة للحفظ والتكرار", surahs: Array.from({ length: 37 }, (_, i) => 78 + i) },
];

function getDistinctCarouselReciters() {
  const seen = new Set();
  const list = [];
  for (const r of getAllReciters()) {
    const key = r.reciterKey || r.name;
    if (!seen.has(key)) {
      seen.add(key);
      list.push(r);
    }
  }
  // Surface reciters who have verified real portraits first for a vivid 3D Coverflow strip
  return list.sort((a, b) => {
    const aHas = getReciterProfile(a).photo ? 0 : 1;
    const bHas = getReciterProfile(b).photo ? 0 : 1;
    return aHas - bHas;
  });
}

let carouselVisualIdx = null;
let carouselTargetIdx = null;
let carouselGlideTimer = null;

function paintBioCarouselAtIndex(wrap, distinct, activeIdx, travelDir = 0) {
  const len = distinct.length;
  const isPlayingNow = !player?.audio?.paused && !radio?.active;

  // Fused 5-card visible 3D coverflow (-2, -1, 0, +1, +2) + 2 outer wrap slots
  const slots = [
    { idx: (activeIdx - 3 + len) % len, cls: "is-hidden-left" },
    { idx: (activeIdx - 2 + len) % len, cls: "is-far-prev" },
    { idx: (activeIdx - 1 + len) % len, cls: "is-prev" },
    { idx: activeIdx, cls: "is-active" },
    { idx: (activeIdx + 1) % len, cls: "is-next" },
    { idx: (activeIdx + 2) % len, cls: "is-far-next" },
    { idx: (activeIdx + 3) % len, cls: "is-hidden-right" },
  ];

  const existing = new Map();
  wrap.querySelectorAll(".bio-card").forEach((el) => existing.set(el.dataset.reciterKey, el));

  const targetKeys = new Set();
  const newlyCreated = [];
  const preparedSlots = [];
  for (const slot of slots) {
    const rec = distinct[slot.idx];
    const key = rec.reciterKey || rec.name;
    if (targetKeys.has(key)) continue;
    targetKeys.add(key);

    let card = existing.get(key);
    const prof = getReciterProfile(rec);
    const ctaText = slot.cls === "is-active" ? (isPlayingNow ? "يتلو الآن ♪" : "استمع للقارئ") : "اختيار";

    if (!card) {
      card = document.createElement("button");
      card.type = "button";
      card.dataset.reciterKey = key;
      card.dataset.reciterId = rec.id;
      const enterCls = travelDir < 0 ? "is-hidden-left" : "is-hidden-right";
      card.className = `glass-panel bio-card ${enterCls}`;
      card.setAttribute("data-lens-bezel", "24");
      card.setAttribute("data-liquid-lens", "");
      card.innerHTML = `
        <div class="bio-card-portrait-ring">
          <img class="reciter-avatar reciter-avatar--coverflow" src="${prof.avatarUrl}" alt="${rec.name}" />
        </div>
        <div class="bio-card-titles">
          <div class="bio-card-name">${rec.name}</div>
          <div class="bio-card-role">${prof.title}</div>
        </div>
        <div class="bio-card-text">${prof.bio}</div>
        <span class="bio-card-cta-pill">${ctaText}</span>
      `;
      const img = card.querySelector("img");
      img?.addEventListener("error", () => {
        img.src = prof.fallbackAvatar;
      });
      card.addEventListener("click", async () => {
        const chosenId = card.dataset.reciterId;
        if (chosenId && chosenId !== getState().last_reciter_id) {
          await selectReciter(chosenId);
        } else if (chosenId === getState().last_reciter_id && player?.audio?.paused) {
          await selectSurah(getState().last_surah, true);
        }
      });
      wrap.appendChild(card);
      newlyCreated.push({ card, targetCls: slot.cls });
    } else {
      preparedSlots.push({ card, rec, ctaText, cls: slot.cls });
    }
  }

  // Commit newly inserted hidden edge slots BEFORE updating existing cards so all 7 cards glide in exact lockstep
  if (newlyCreated.length > 0) {
    void wrap.offsetWidth;
  }

  for (const item of preparedSlots) {
    delete item.card.dataset.leaving;
    item.card.dataset.reciterId = item.rec.id;
    const ctaEl = item.card.querySelector(".bio-card-cta-pill");
    if (ctaEl) ctaEl.textContent = item.ctaText;
    item.card.className = `glass-panel bio-card ${item.cls}`;
    item.card.setAttribute("data-lens-bezel", "24");
    item.card.setAttribute("data-liquid-lens", "");
  }

  // Smoothly animate exiting cards off-stage instead of abruptly removing DOM nodes
  for (const [key, oldCard] of existing.entries()) {
    if (targetKeys.has(key)) continue;
    if (!oldCard.dataset.leaving) {
      oldCard.dataset.leaving = "1";
      oldCard.removeAttribute("data-liquid-lens");
      const exitCls = travelDir < 0 ? "is-hidden-right" : "is-hidden-left";
      oldCard.className = `glass-panel bio-card ${exitCls}`;
      setTimeout(() => {
        if (oldCard.dataset.leaving === "1") {
          oldCard.remove();
        }
      }, 480);
    }
  }

  for (const item of newlyCreated) {
    item.card.className = `glass-panel bio-card ${item.targetCls}`;
  }

  // Keep WebGL2 liquid lenses synced at full 60fps for the entire Coverflow glide duration
  getWebGLGlassEngine()?.trackLensesFor?.(540);

  carouselVisualIdx = activeIdx;

  if (els["bio-coverflow-dots"]) {
    const dotCount = 7;
    const half = Math.floor(dotCount / 2);
    const dFrag = document.createDocumentFragment();
    for (let offset = -half; offset <= half; offset += 1) {
      const targetIdx = (activeIdx + offset + len) % len;
      const dot = document.createElement("button");
      dot.type = "button";
      dot.className = `coverflow-dot${offset === 0 ? " active" : ""}`;
      dot.ariaLabel = distinct[targetIdx].name;
      dot.addEventListener("click", () => selectReciter(distinct[targetIdx].id));
      dFrag.appendChild(dot);
    }
    els["bio-coverflow-dots"].replaceChildren(dFrag);
  }
  if (els["bio-coverflow-counter"]) {
    els["bio-coverflow-counter"].textContent = `${toArabicDigits(activeIdx + 1)} / ${toArabicDigits(len)}`;
  }
}

function renderPhoneSnapCarousel(wrap, distinct, targetIdx) {
  const isPlayingNow = !player?.audio?.paused && !radio?.active;
  const maxItems = Math.min(distinct.length, 24);
  const subset = distinct.slice(0, maxItems);
  const cur = distinct[targetIdx];
  if (cur && !subset.some((r) => (r.reciterKey || r.name) === (cur.reciterKey || cur.name))) {
    subset.unshift(cur);
  }
  const frag = document.createDocumentFragment();
  subset.forEach((rec, i) => {
    const key = rec.reciterKey || rec.name;
    const isActive = key === (cur?.reciterKey || cur?.name);
    const prof = getReciterProfile(rec);
    const card = document.createElement("button");
    card.type = "button";
    card.dataset.reciterKey = key;
    card.dataset.reciterId = rec.id;
    card.className = `glass-panel bio-card phone-snap-card${isActive ? " is-active" : ""}`;
    card.innerHTML = `
      <div class="bio-card-portrait-ring">
        <img class="reciter-avatar reciter-avatar--coverflow" src="${prof.avatarUrl}" alt="${rec.name}" loading="lazy" />
      </div>
      <div class="bio-card-titles">
        <div class="bio-card-name">${rec.name}</div>
        <div class="bio-card-role">${prof.title}</div>
      </div>
      <div class="bio-card-text">${prof.bio}</div>
      <span class="bio-card-cta-pill">${isActive ? (isPlayingNow ? "يتلو الآن" : "استمع للقارئ") : "اختيار"}</span>
    `;
    const img = card.querySelector("img");
    img?.addEventListener("error", () => { img.src = prof.fallbackAvatar; });
    card.addEventListener("click", async () => {
      if (rec.id !== getState().last_reciter_id) {
        await selectReciter(rec.id);
      } else if (player?.audio?.paused) {
        await selectSurah(getState().last_surah, true);
      }
    });
    frag.appendChild(card);
  });
  wrap.classList.add("is-phone-snap");
  wrap.replaceChildren(frag);
  const activeCard = wrap.querySelector(".phone-snap-card.is-active");
  if (activeCard) {
    requestAnimationFrame(() => {
      const wrapRect = wrap.getBoundingClientRect();
      const cardRect = activeCard.getBoundingClientRect();
      const delta = (cardRect.left + cardRect.width / 2) - (wrapRect.left + wrapRect.width / 2);
      if (Math.abs(delta) > 1) {
        wrap.scrollBy({ left: delta, behavior: "instant" });
      }
    });
  }
  if (els["bio-coverflow-counter"]) {
    els["bio-coverflow-counter"].textContent = `${toArabicDigits(targetIdx + 1)} / ${toArabicDigits(distinct.length)}`;
  }
}

function renderReciterBioCarousel() {
  const wrap = els["reciter-bio-carousel"];
  if (!wrap) return;
  const distinct = getDistinctCarouselReciters();
  if (!distinct.length) return;

  const cur = getReciterById(getState().last_reciter_id);
  const curKey = cur?.reciterKey || cur?.name;
  let targetIdx = distinct.findIndex((r) => (r.reciterKey || r.name) === curKey);
  if (targetIdx < 0) targetIdx = 0;

  if (document.documentElement.dataset.deviceClass === "phone") {
    if (carouselGlideTimer) {
      clearTimeout(carouselGlideTimer);
      carouselGlideTimer = null;
    }
    carouselVisualIdx = targetIdx;
    carouselTargetIdx = targetIdx;
    renderPhoneSnapCarousel(wrap, distinct, targetIdx);
    return;
  }
  if (wrap.classList.contains("is-phone-snap")) {
    wrap.classList.remove("is-phone-snap");
    wrap.replaceChildren();
    carouselVisualIdx = null;
  }

  if (carouselGlideTimer && carouselTargetIdx === targetIdx) {
    return;
  }
  if (carouselGlideTimer) {
    clearTimeout(carouselGlideTimer);
    carouselGlideTimer = null;
  }
  carouselTargetIdx = targetIdx;

  const len = distinct.length;
  const homeHidden = els["home-panel"]?.classList.contains("hidden");
  if (carouselVisualIdx === null || homeHidden || carouselVisualIdx === targetIdx || len <= 1) {
    wrap.classList.remove("is-gliding");
    paintBioCarouselAtIndex(wrap, distinct, targetIdx, 0);
    return;
  }

  const startIdx = ((carouselVisualIdx % len) + len) % len;
  let diff = (targetIdx - startIdx + len) % len;
  if (diff > len / 2) diff -= len;
  const dir = diff >= 0 ? 1 : -1;
  const absSteps = Math.abs(diff);

  if (absSteps === 1) {
    wrap.classList.remove("is-gliding");
    paintBioCarouselAtIndex(wrap, distinct, targetIdx, dir);
    return;
  }

  // Build ordered roll hops ending cleanly on adjacent approach -> targetIdx
  const hops = [];
  if (absSteps <= 6) {
    for (let s = 1; s <= absSteps; s += 1) {
      hops.push((startIdx + s * dir + len) % len);
    }
  } else {
    const intermediateCount = 5;
    for (let i = 1; i <= intermediateCount; i += 1) {
      const frac = i / (intermediateCount + 2.5);
      const stepOffset = Math.max(1, Math.round(absSteps * frac));
      const hIdx = (startIdx + stepOffset * dir + len) % len;
      if (hops[hops.length - 1] !== hIdx && hIdx !== targetIdx) {
        hops.push(hIdx);
      }
    }
    const prevAdj = (targetIdx - dir + len) % len;
    if (hops[hops.length - 1] !== prevAdj && prevAdj !== startIdx) {
      hops.push(prevAdj);
    }
    hops.push(targetIdx);
  }

  let hopCursor = 0;
  wrap.classList.add("is-gliding");

  const runNextHop = () => {
    const nextIdx = hops[hopCursor];
    const isFinal = hopCursor === hops.length - 1;
    if (isFinal) {
      wrap.classList.remove("is-gliding");
    }
    paintBioCarouselAtIndex(wrap, distinct, nextIdx, dir);
    hopCursor += 1;
    if (!isFinal) {
      // Decelerate naturally as the Coverflow approaches the chosen reciter
      const progress = hopCursor / hops.length;
      const delay = Math.round(75 + progress * progress * 125);
      carouselGlideTimer = setTimeout(runNextHop, delay);
    } else {
      carouselGlideTimer = null;
    }
  };

  runNextHop();
}

function stepBioCarousel(delta) {
  const distinct = getDistinctCarouselReciters();
  if (!distinct.length) return;
  const cur = getReciterById(getState().last_reciter_id);
  const curKey = cur?.reciterKey || cur?.name;
  let idx = distinct.findIndex((r) => (r.reciterKey || r.name) === curKey);
  if (idx < 0) idx = 0;
  const next = distinct[(idx + delta + distinct.length) % distinct.length];
  if (next) {
    sfx.card(delta);
    selectReciter(next.id);
  }
}

function stepSurahByWheel(delta) {
  const cur = getState().last_surah || 1;
  const next = cur + delta > 114 ? 1 : cur + delta < 1 ? 114 : cur + delta;
  const keepPlaying = Boolean(player && !player.audio.paused && !radio?.active);
  selectSurah(next, keepPlaying);
}

function stepVariantByWheel(delta) {
  const curReciter = getReciterById(getState().last_reciter_id);
  const variants = curReciter ? getReciterVariants(curReciter.id) : [];
  if (variants.length <= 1) {
    stepBioCarousel(delta);
    return;
  }
  const idx = variants.findIndex((v) => v.id === curReciter.id);
  const next = variants[((idx >= 0 ? idx : 0) + delta + variants.length) % variants.length];
  if (next) selectReciter(next.id);
}

function bindWheelStep(el, onStep, cooldownMs = 210, threshold = 32) {
  if (!el) return;
  let acc = 0;
  let lastStepAt = 0;
  el.addEventListener(
    "wheel",
    (e) => {
      const delta = Math.abs(e.deltaY) >= Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (Math.abs(delta) < 2) return;
      e.preventDefault();
      e.stopPropagation();
      const now = performance.now();
      if (now - lastStepAt < cooldownMs) {
        acc = 0;
        return;
      }
      acc += delta;
      if (Math.abs(acc) < threshold) return;
      const dir = acc > 0 ? 1 : -1;
      acc = 0;
      lastStepAt = now;
      onStep(dir);
    },
    { passive: false }
  );
}

function updateFridayBanner() {
  if (!els["friday-kahf-banner"]) return;
  const isFriday = new Date().getDay() === 5;
  els["friday-kahf-banner"].classList.toggle("hidden", !isFriday);
}

function syncSliderFill(slider) {
  if (!slider) return;
  const min = Number(slider.min || 0);
  const max = Number(slider.max || 100);
  const val = Number(slider.value || 0);
  const pct = max > min ? Math.max(0, Math.min(100, ((val - min) / (max - min)) * 100)) : 0;
  slider.style.setProperty("--slider-pct", `${pct.toFixed(1)}%`);
}

function setSwitchUI(sw, enabled) {
  if (!sw) return;
  sw.classList.toggle("active", enabled);
  sw.setAttribute("aria-checked", enabled ? "true" : "false");
  sw.closest(".settings-row--switch")?.classList.toggle("is-off", !enabled);
}

function updateSubtitleSwitchUI(enabled) {
  setSwitchUI(els["setting-subtitle-toggle"], enabled);
}

const UI_THEMES = [
  { id: "liquid_glass", label: "الزجاج السائل (الافتراضي)", swatch: "linear-gradient(135deg,#38bdf8,#0c1e38)" },
  { id: "vinyl_studio", label: "قرص الفينيل الذهبي", swatch: "linear-gradient(135deg,#fbbf24,#25190f)" },
  { id: "retro_cassette", label: "كاسيت كلاسيكي دوّار", swatch: "linear-gradient(135deg,#fb923c,#1a2126)" },
  { id: "editorial_mushaf", label: "المصحف الأندلسي الفاخر", swatch: "linear-gradient(135deg,#f5cd78,#2c1e10)" },
  { id: "minimal_swiss", label: "الشبكة السويسرية", swatch: "linear-gradient(135deg,#f8fafc,#0a0c10)" },
  { id: "cosmic_hud", label: "واجهة الكون HUD", swatch: "linear-gradient(135deg,#38bdf8,#818cf8)" },
  { id: "clay_soft", label: "الصلصال ثلاثي الأبعاد", swatch: "linear-gradient(135deg,#a5f3fc,#3b4d7a)" },
  { id: "island_split", label: "الجُزر الزمردية المنقسمة", swatch: "linear-gradient(135deg,#34d399,#07261e)" },
];

const LEGACY_THEME_REMAP = {
  mushaf_parchment: "editorial_mushaf",
  masjid_emerald: "island_split",
  madinah_sandstone: "vinyl_studio",
  midnight_oled: "minimal_swiss",
  frosted_ceramic: "clay_soft",
  nordic_mist: "cosmic_hud",
  ottoman_lapis: "retro_cassette",
};

function applyUiTheme(themeId = "liquid_glass") {
  const mapped = LEGACY_THEME_REMAP[themeId] || themeId;
  const valid = UI_THEMES.some((t) => t.id === mapped) ? mapped : "liquid_glass";
  document.documentElement.classList.add("theme-switching");
  if (valid === "liquid_glass") {
    document.documentElement.removeAttribute("data-ui-theme");
  } else {
    document.documentElement.setAttribute("data-ui-theme", valid);
  }
  void document.documentElement.offsetHeight;
  requestAnimationFrame(() => document.documentElement.classList.remove("theme-switching"));
  getWebGLGlassEngine()?.invalidateLenses?.(true);
}

function formatSyncOffsetLabel(ms) {
  const v = Math.round(Number(ms) || 0);
  return `${v >= 0 ? "+" : ""}${v}ms`;
}

function applySyncOffsetMs(ms, persist = false) {
  const clean = player?.setSyncOffsetMs ? player.setSyncOffsetMs(ms) : Math.max(-1500, Math.min(1500, Math.round(Number(ms) || 0)));
  const txt = formatSyncOffsetLabel(clean);
  if (els["setting-sync-offset-slider"]) {
    els["setting-sync-offset-slider"].value = String(clean);
    syncSliderFill(els["setting-sync-offset-slider"]);
  }
  if (els["setting-sync-offset-val"]) els["setting-sync-offset-val"].textContent = txt;
  if (els["zen-sync-offset-label"]) els["zen-sync-offset-label"].textContent = txt;
  if (persist) updateState({ sync_offset_ms: clean }, true);
  return clean;
}

function applyOptionalFeatureToggles(state = getState()) {
  const breathingOn = Boolean(state.breathing_focus_enabled);
  const progressOn = state.ayah_progress_ring_enabled !== false;
  const zenSyncOn = state.zen_sync_controls_enabled !== false;
  document.documentElement.classList.toggle("breathing-focus-active", breathingOn);
  document.documentElement.classList.toggle("no-progress-ring", !progressOn);
  els["app-shell"]?.classList.toggle("has-zen-sync-bar", zenSyncOn);
  setSwitchUI(els["setting-breathing-toggle"], breathingOn);
  setSwitchUI(els["setting-progress-ring-toggle"], progressOn);
  setSwitchUI(els["setting-zen-sync-toggle"], zenSyncOn);
  const lowRamOn = Boolean(state.low_ram_mode);
  document.documentElement.classList.toggle("low-ram-mode", lowRamOn);
  getWebGLGlassEngine()?.setPreferences?.({ lowRamMode: lowRamOn });
  if (visualizer) {
    if (lowRamOn) {
      visualizer.setPlaying(false, null);
    } else {
      const playingNow = Boolean(radio?.active ? radio.isPlaying : !player?.audio?.paused);
      if (playingNow) visualizer.setPlaying(true, player?.audio || null);
    }
  }
  setSwitchUI(els["setting-low-ram-toggle"], lowRamOn);
  setSwitchUI(els["setting-lock-media-toggle"], state.lock_screen_controls_enabled !== false);
}

let ambientLockTimer = null;
function updateAmbientLockScreen() {
  const screen = els["ambient-lock-screen"];
  if (!screen || screen.classList.contains("hidden")) return;
  const now = new Date();
  if (els["ambient-lock-clock"]) {
    els["ambient-lock-clock"].textContent = now.toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit", hour12: true });
  }
  if (els["ambient-lock-date"]) {
    try {
      els["ambient-lock-date"].textContent = new Intl.DateTimeFormat("ar-EG-u-ca-islamic", { weekday: "long", day: "numeric", month: "long", year: "numeric" }).format(now);
    } catch {
      els["ambient-lock-date"].textContent = now.toLocaleDateString("ar-EG");
    }
  }
  const st = getState();
  const surah = getSurahByNumber(st.last_surah);
  const reciter = getReciterById(st.last_reciter_id);
  const ayahNum = lastActiveAyah || 1;
  const ayahObj = surah?.ayahs?.find((a) => a.n === ayahNum) || surah?.ayahs?.[0];
  if (els["ambient-lock-ayah"] && surah && ayahObj) {
    els["ambient-lock-ayah"].textContent = `${formatAyahText(surah.n, ayahObj)} ﴿${toArabicDigits(ayahObj.n)}﴾`;
  }
  if (els["ambient-lock-meta"]) {
    els["ambient-lock-meta"].textContent = `${surah?.name || "سُورَةُ الفَاتِحَةِ"} • آية ${toArabicDigits(ayahObj?.n || 1)} — ${reciter?.name || ""}`;
  }
}

function setAmbientLockOpen(open) {
  const screen = els["ambient-lock-screen"];
  if (!screen) return;
  screen.classList.toggle("hidden", !open);
  clearInterval(ambientLockTimer);
  if (open) {
    updateAmbientLockScreen();
    ambientLockTimer = setInterval(updateAmbientLockScreen, 1000);
  }
}

function updateNotchSwitchUI(enabled) {
  setSwitchUI(els["setting-notch-toggle"], enabled);
}

function updateNotchAutohideSwitchUI(enabled) {
  setSwitchUI(els["setting-notch-autohide-toggle"], enabled);
}

function updateSfxSwitchUI(enabled) {
  setSwitchUI(els["setting-sfx-toggle"], enabled);
}

const notchBroadcast = typeof BroadcastChannel !== "undefined" ? new BroadcastChannel("uns_notch_channel") : null;
let notchLastEmitMs = 0;
let cachedPrayerSnap = { key: "", data: null };
let cachedAyahTokensSnap = { key: "", formattedAyah: "", tokens: [] };

function buildNotchSyncPayload() {
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);
  const isIntroBismillah = lastActiveAyah === 0;
  const targetAyahNum = lastActiveAyah > 0 ? lastActiveAyah : (stickyFullscreenAyah || 1);
  const ayahObj = surah?.ayahs?.find((a) => a.n === targetAyahNum) || surah?.ayahs?.[0];
  const surahNum = surah?.n || 1;
  const resolvedAyahNum = isIntroBismillah ? 0 : (ayahObj?.n || 1);
  const tokenCacheKey = `${surahNum}:${resolvedAyahNum}`;
  if (cachedAyahTokensSnap.key !== tokenCacheKey) {
    const formattedAyah = isIntroBismillah
      ? "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ"
      : surah && ayahObj
        ? formatAyahText(surah.n, ayahObj)
        : "";
    const ayahTokens = isIntroBismillah ? [] : (formattedAyah ? tokenizeAyahWords(formattedAyah) : []);
    cachedAyahTokensSnap = { key: tokenCacheKey, formattedAyah, tokens: ayahTokens };
  }
  const formattedAyah = cachedAyahTokensSnap.formattedAyah;
  const ayahTokens = cachedAyahTokensSnap.tokens;

  const activeWord = isIntroBismillah ? null : lastActiveWord;

  const city = state.prayer_city || "cairo";
  const bucket30s = Math.floor(Date.now() / 30000);
  const prayerCacheKey = `${city}:${bucket30s}`;
  if (cachedPrayerSnap.key !== prayerCacheKey) {
    cachedPrayerSnap = { key: prayerCacheKey, data: computePrayerTimesForCity(city) };
  }
  const pData = cachedPrayerSnap.data;
  const prayers = (pData?.items || []).map((p, idx) => ({
    name: p.label,
    time: p.formatted,
    isNext: idx === pData?.nextIndex,
  }));
  const activeAmbientIds = AMBIENT_TRACKS.filter((t) => (ambient?.levels?.[t.id] || 0) > 0.01).map((t) => t.id);

  return {
    playing: Boolean(radio?.active ? radio.isPlaying : !player?.audio?.paused),
    radioActive: Boolean(radio?.active),
    reciterPhoto: prof.avatarUrl,
    reciterName: reciter?.name || "",
    readingLabel: `${reciter?.readingTypeLabel || "المصحف المرتل"} • ${reciter?.riwaya || "حفص عن عاصم"}`,
    surahNum,
    surahName: surah?.name || "سُورَةُ الفَاتِحَةِ",
    ayahNum: resolvedAyahNum,
    activeWordIndex: activeWord,
    ayahText: formattedAyah ? `${formattedAyah} ﴿${toArabicDigits(ayahObj.n)}﴾` : "",
    ayahTokens,
    currentSecs: player?.audio?.currentTime || 0,
    durationSecs: Number.isFinite(player?.audio?.duration) ? player.audio.duration : 0,
    cityLabel: pData?.city?.name || "القاهرة",
    nextPrayerName: pData?.nextPrayer?.label || "العصر",
    nextPrayerTime: pData?.nextPrayer?.formatted || "--:--",
    nextPrayerDelta: pData ? `بعد ${formatCountdownAr(pData.remainingMins)}` : "",
    nextPrayerShort: pData?.nextPrayer ? `${pData.nextPrayer.label} • ${formatCountdownAr(pData.remainingMins)}` : "",
    prayers,
    activeAmbientIds,
    sfx_enabled: state.sfx_enabled !== false,
    sfx_volume: state.sfx_volume ?? 0.85,
    notch_autohide: state.notch_autohide !== false,
  };
}

function publishNotchSync(immediate = false) {
  if (!surahs?.length) return;
  const now = Date.now();
  if (!immediate && now - notchLastEmitMs < 500) return;
  notchLastEmitMs = now;
  const st = getState();
  const notchOn = st.notch_enabled !== false;
  const smtcOn = st.lock_screen_controls_enabled !== false;
  const lockOpen = Boolean(els["ambient-lock-screen"] && !els["ambient-lock-screen"].classList.contains("hidden"));
  if (!notchOn && !smtcOn && !lockOpen) return;

  const payload = buildNotchSyncPayload();
  if (notchOn) {
    if (window.__TAURI__?.event?.emit) {
      window.__TAURI__.event.emit("uns:notch-sync", payload).catch(() => {});
    } else {
      notchBroadcast?.postMessage({ type: "sync", payload });
    }
  }
  updateAmbientLockScreen();
  if (invoke) {
    invoke("update_lock_screen_media", {
      enabled: smtcOn,
      playing: Boolean(payload.playing),
      title: `${payload.surahName} • آية ${toArabicDigits(payload.ayahNum)}`,
      artist: payload.reciterName || "أُنس للقرآن الكريم",
      coverRelPath: payload.reciterPhoto || null,
      positionSecs: Number(payload.currentSecs) || 0,
      durationSecs: Number(payload.durationSecs) || 0,
    }).catch(() => {});
  }
}

function handleNotchAction(msg) {
  if (!msg?.action) return;
  const { action } = msg;
  if (action === "request-sync") {
    publishNotchSync(true);
  } else if (action === "focus-main") {
    invoke?.("focus_main_window").catch(() => {});
    window.focus();
  } else if (action === "focus-reader") {
    switchWorkspaceMode("reader");
    invoke?.("focus_main_window").catch(() => {});
    window.focus();
  } else if (action === "toggle-play") {
    if (radio?.active) {
      radio.stop();
      renderPlayerMetadata();
    } else {
      player?.togglePlayPause();
    }
  } else if (action === "prev-surah") {
    const cur = getState().last_surah || 1;
    selectSurah(cur > 1 ? cur - 1 : 114, true);
  } else if (action === "next-surah") {
    const cur = getState().last_surah || 1;
    selectSurah(cur < 114 ? cur + 1 : 1, true);
  } else if (action === "seek-by") {
    if (!radio?.active) player?.seekBy(Number(msg.delta) || 0);
  } else if (action === "seek-pct") {
    if (!radio?.active && Number.isFinite(player?.audio?.duration) && player.audio.duration > 0) {
      player.audio.currentTime = ((Number(msg.pct) || 0) / 100) * player.audio.duration;
      player.emitSyncPosition();
    }
  } else if (action === "toggle-ambient" && msg.id) {
    const curLvl = ambient?.levels?.[msg.id] || 0;
    ambient?.setLevel(msg.id, curLvl > 0.01 ? 0 : 0.48);
    if (!els["ambient-popover"]?.classList.contains("hidden")) renderAmbientPopover();
    publishNotchSync(true);
  } else if (action === "mute-ambient") {
    ambient?.muteAll();
    if (!els["ambient-popover"]?.classList.contains("hidden")) renderAmbientPopover();
    publishNotchSync(true);
  } else if (action === "toggle-radio") {
    els["radio-toggle-btn"]?.click();
  } else if (action === "toggle-zen") {
    setZenMode(!els["app-shell"]?.classList.contains("zen-mode"));
    invoke?.("focus_main_window").catch(() => {});
  }
}

function renderPhoneHomeWidgets() {
  if (document.documentElement.dataset.deviceClass !== "phone") return;
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);

  if (els["phone-topbar-avatar"]) {
    els["phone-topbar-avatar"].src = prof.avatarUrl;
    els["phone-topbar-avatar"].onerror = () => { els["phone-topbar-avatar"].src = prof.fallbackAvatar; };
  }
  if (els["phone-continue-title"] && surah) {
    els["phone-continue-title"].textContent = surah.name;
  }
  if (els["phone-continue-sub"] && reciter) {
    els["phone-continue-sub"].textContent = `${reciter.name} • ${getVariantShortLabel(reciter)}`;
  }

  const strip = els["phone-variant-strip"];
  if (strip && reciter) {
    const variants = getReciterVariants(reciter.id);
    if (variants.length > 1) {
      strip.classList.remove("hidden");
      const frag = document.createDocumentFragment();
      for (const v of variants) {
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = `variant-chip${v.id === reciter.id ? " active" : ""}`;
        chip.textContent = getVariantShortLabel(v);
        chip.addEventListener("click", () => {
          if (v.id !== getState().last_reciter_id) {
            selectReciter(v.id, !player?.audio?.paused || Boolean(radio?.active));
          }
        });
        frag.appendChild(chip);
      }
      strip.replaceChildren(frag);
    } else {
      strip.classList.add("hidden");
      strip.replaceChildren();
    }
  }
}

function renderTvHomeShelves() {
  if (document.documentElement.dataset.deviceClass !== "tv") return;
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);

  if (els["tv-hero-avatar"]) {
    els["tv-hero-avatar"].src = prof.avatarUrl;
    els["tv-hero-avatar"].onerror = () => { els["tv-hero-avatar"].src = prof.fallbackAvatar; };
  }
  if (els["tv-hero-surah"] && surah) {
    els["tv-hero-surah"].textContent = radio?.active ? "إذاعة القرآن الكريم — القاهرة" : surah.name;
  }
  if (els["tv-hero-reciter"] && reciter) {
    els["tv-hero-reciter"].textContent = radio?.active
      ? "بث مباشر على الهواء الآن"
      : `${reciter.name} — ${reciter.readingTypeLabel || reciter.style}${reciter.eraLabel ? ` • ${reciter.eraLabel}` : ""}`;
  }

  const recShelf = els["tv-reciters-shelf"];
  if (recShelf) {
    const distinct = getDistinctCarouselReciters().slice(0, 18);
    const curKey = reciter?.reciterKey || reciter?.name;
    const frag = document.createDocumentFragment();
    for (const r of distinct) {
      const rp = getReciterProfile(r);
      const active = (r.reciterKey || r.name) === curKey;
      const card = document.createElement("button");
      card.type = "button";
      card.setAttribute("role", "listitem");
      card.className = `glass-panel tv-shelf-card${active ? " active" : ""}`;
      card.innerHTML = `
        <div class="tv-shelf-avatar-wrap">
          <img class="tv-shelf-avatar" src="${rp.avatarUrl}" alt="${r.name}" loading="lazy" />
        </div>
        <div class="tv-shelf-name">${r.name}</div>
        <div class="tv-shelf-role">${rp.title}</div>
      `;
      const img = card.querySelector("img");
      img?.addEventListener("error", () => { img.src = rp.fallbackAvatar; });
      card.addEventListener("click", async () => {
        await selectReciter(r.id, true);
      });
      frag.appendChild(card);
    }
    recShelf.replaceChildren(frag);
  }

  const surahShelf = els["tv-surahs-shelf"];
  if (surahShelf) {
    const quickNums = [1, 2, 18, 36, 55, 67, 78, ...(state.favorites || [])];
    const uniqueNums = [...new Set(quickNums)].filter((n) => n >= 1 && n <= 114).slice(0, 14);
    const frag = document.createDocumentFragment();
    for (const n of uniqueNums) {
      const sObj = getSurahByNumber(n);
      if (!sObj) continue;
      const card = document.createElement("button");
      card.type = "button";
      card.setAttribute("role", "listitem");
      card.className = `glass-panel tv-surah-card${n === state.last_surah ? " active" : ""}`;
      card.innerHTML = `
        <span class="tv-surah-num">${toArabicDigits(n)}</span>
        <span class="tv-surah-name">${sObj.name}</span>
        <span class="tv-surah-meta">${formatRevelationType(sObj.type)} • ${toArabicDigits(sObj.ayahs.length)} آية</span>
      `;
      card.addEventListener("click", async () => {
        await selectSurah(n, true);
        switchWorkspaceMode("tv-now");
      });
      frag.appendChild(card);
    }
    surahShelf.replaceChildren(frag);
  }
}

function renderTvNowPlaying() {
  if (document.documentElement.dataset.deviceClass !== "tv") return;
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);

  if (els["tv-np-avatar"]) {
    els["tv-np-avatar"].src = prof.avatarUrl;
    els["tv-np-avatar"].onerror = () => { els["tv-np-avatar"].src = prof.fallbackAvatar; };
  }
  if (els["tv-np-surah"] && surah) {
    els["tv-np-surah"].textContent = radio?.active ? "إذاعة القرآن الكريم" : surah.name;
  }
  if (els["tv-np-reciter"] && reciter) {
    els["tv-np-reciter"].textContent = radio?.active ? "القاهرة — بث مباشر" : reciter.name;
  }
  if (els["tv-np-style"] && reciter) {
    els["tv-np-style"].textContent = radio?.active
      ? "البث الإذاعي المباشر"
      : `${reciter.readingTypeLabel || reciter.style}${reciter.eraLabel ? ` • ${reciter.eraLabel}` : ""}`;
  }

  const isPlaying = Boolean(radio?.active ? radio.isPlaying : !player?.audio?.paused);
  if (els["tv-np-play-btn"]) {
    els["tv-np-play-btn"].textContent = isPlaying ? "إيقاف مؤقت" : "تشغيل التلاوة";
  }
  const repMap = { auto_next: "التكرار: تلقائي", surah: "التكرار: السورة", none: "التكرار: متوقف" };
  if (els["tv-np-repeat-btn"]) {
    els["tv-np-repeat-btn"].textContent = repMap[state.repeat_mode] || "التكرار";
  }
  if (els["tv-np-speed-btn"]) {
    els["tv-np-speed-btn"].innerHTML = `السرعة: <bdi>${state.speed || 1}x</bdi>`;
  }
  if (els["tv-np-sync-val"]) {
    els["tv-np-sync-val"].textContent = formatSyncOffsetLabel(state.sync_offset_ms ?? 75);
  }
  if (els["tv-np-vol-val"]) {
    els["tv-np-vol-val"].textContent = `${toArabicDigits(Math.round((state.volume ?? 0.85) * 100))}%`;
  }
  if (els["tv-np-radio-btn"]) {
    els["tv-np-radio-btn"].classList.toggle("active", Boolean(radio?.active));
  }

  updateLiveAyahStages(lastActiveAyah, lastActiveWord);
}

function updateLiveAyahStages(ayahNum, wordNum) {
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  if (!surah?.ayahs?.length) return;

  const renderWordsInto = (container, text, activeWordIdx, suffixNum) => {
    if (!container) return;
    const tokens = tokenizeAyahWords(text);
    const frag = document.createDocumentFragment();
    tokens.forEach((tok, idx) => {
      const span = document.createElement("span");
      if (tok.wordIndex !== null) {
        span.className = `ayah-word${tok.wordIndex === activeWordIdx ? " is-active-word" : ""}`;
        span.dataset.word = String(tok.wordIndex);
      }
      span.textContent = idx < tokens.length - 1 ? `${tok.text} ` : tok.text;
      frag.appendChild(span);
    });
    if (suffixNum) {
      const marker = document.createElement("span");
      marker.className = "ayah-marker";
      marker.textContent = ` ﴿${toArabicDigits(suffixNum)}﴾`;
      frag.appendChild(marker);
    }
    container.replaceChildren(frag);
  };

  if (ayahNum === 0) {
    if (els["phone-np-ayah-box"]) {
      els["phone-np-ayah-box"].textContent = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
    }
    if (els["tv-np-ayah-prev"]) els["tv-np-ayah-prev"].textContent = "";
    if (els["tv-np-ayah-current"]) els["tv-np-ayah-current"].textContent = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
    if (els["tv-np-ayah-next"]) {
      const firstAyah = surah.ayahs[0];
      els["tv-np-ayah-next"].textContent = firstAyah ? `${formatAyahText(surah.n, firstAyah)} ﴿${toArabicDigits(firstAyah.n)}﴾` : "";
    }
    return;
  }

  const targetNum = ayahNum || 1;
  const idx = surah.ayahs.findIndex((a) => a.n === targetNum);
  const curAyah = idx >= 0 ? surah.ayahs[idx] : surah.ayahs[0];
  if (!curAyah) return;
  const formatted = formatAyahText(surah.n, curAyah);

  if (els["phone-np-ayah-box"] && !els["phone-now-playing-sheet"]?.classList.contains("hidden")) {
    renderWordsInto(els["phone-np-ayah-box"], formatted, wordNum, curAyah.n);
  }
  if (els["tv-np-ayah-current"] && !els["tv-now-playing-view"]?.classList.contains("hidden")) {
    renderWordsInto(els["tv-np-ayah-current"], formatted, wordNum, curAyah.n);
    const prevAyah = idx > 0 ? surah.ayahs[idx - 1] : null;
    const nextAyah = idx >= 0 && idx + 1 < surah.ayahs.length ? surah.ayahs[idx + 1] : null;
    if (els["tv-np-ayah-prev"]) {
      els["tv-np-ayah-prev"].textContent = prevAyah ? `${formatAyahText(surah.n, prevAyah)} ﴿${toArabicDigits(prevAyah.n)}﴾` : "";
    }
    if (els["tv-np-ayah-next"]) {
      els["tv-np-ayah-next"].textContent = nextAyah ? `${formatAyahText(surah.n, nextAyah)} ﴿${toArabicDigits(nextAyah.n)}﴾` : "";
    }
  }
}

function updatePhonePlayerSync() {
  const state = getState();
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);
  const surah = getSurahByNumber(state.last_surah);
  const isPlaying = Boolean(radio?.active ? radio.isPlaying : !player?.audio?.paused);

  if (els["phone-mini-avatar"]) {
    els["phone-mini-avatar"].src = prof.avatarUrl;
    els["phone-mini-avatar"].onerror = () => { els["phone-mini-avatar"].src = prof.fallbackAvatar; };
  }
  if (els["phone-np-avatar"]) {
    els["phone-np-avatar"].src = prof.avatarUrl;
    els["phone-np-avatar"].onerror = () => { els["phone-np-avatar"].src = prof.fallbackAvatar; };
  }

  if (radio?.active) {
    if (els["phone-mini-surah"]) els["phone-mini-surah"].textContent = "إذاعة القرآن الكريم — القاهرة";
    if (els["phone-mini-reciter"]) els["phone-mini-reciter"].textContent = radio.isPlaying ? "بث مباشر" : "جاري الاتصال...";
    if (els["phone-np-surah"]) els["phone-np-surah"].textContent = "إذاعة القرآن الكريم — القاهرة";
    if (els["phone-np-reciter"]) els["phone-np-reciter"].textContent = "بث مباشر على الهواء";
  } else {
    if (els["phone-mini-surah"] && surah) els["phone-mini-surah"].textContent = surah.name;
    if (els["phone-mini-reciter"] && reciter) els["phone-mini-reciter"].textContent = reciter.name;
    if (els["phone-np-surah"] && surah) els["phone-np-surah"].textContent = surah.name;
    if (els["phone-np-reciter"] && reciter) els["phone-np-reciter"].textContent = `${reciter.name} • ${getVariantShortLabel(reciter)}`;
  }

  els["phone-mini-play-icon"]?.classList.toggle("hidden", isPlaying);
  els["phone-mini-pause-icon"]?.classList.toggle("hidden", !isPlaying);
  els["phone-np-play-icon"]?.classList.toggle("hidden", isPlaying);
  els["phone-np-pause-icon"]?.classList.toggle("hidden", !isPlaying);

  if (els["phone-np-fav-btn"] && surah) {
    els["phone-np-fav-btn"].classList.toggle("active", state.favorites.includes(surah.n));
  }
  if (els["phone-np-repeat"]) {
    els["phone-np-repeat"].classList.toggle("active", state.repeat_mode !== "none");
  }
  if (els["phone-act-speed-label"]) {
    els["phone-act-speed-label"].innerHTML = `السرعة <bdi>${state.speed || 1}x</bdi>`;
  }
  els["phone-act-radio"]?.classList.toggle("active", Boolean(radio?.active));

  const npVariants = els["phone-np-variants"];
  if (npVariants && reciter && !radio?.active) {
    const variants = getReciterVariants(reciter.id);
    if (variants.length > 1) {
      npVariants.classList.remove("hidden");
      const frag = document.createDocumentFragment();
      for (const v of variants) {
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = `variant-chip${v.id === reciter.id ? " active" : ""}`;
        chip.textContent = getVariantShortLabel(v);
        chip.addEventListener("click", () => {
          if (v.id !== getState().last_reciter_id) {
            selectReciter(v.id, !player?.audio?.paused);
          }
        });
        frag.appendChild(chip);
      }
      npVariants.replaceChildren(frag);
    } else {
      npVariants.classList.add("hidden");
      npVariants.replaceChildren();
    }
  }
}

function openPhoneNowPlaying() {
  updatePhonePlayerSync();
  els["phone-now-playing-sheet"]?.classList.remove("hidden");
  updateLiveAyahStages(lastActiveAyah, lastActiveWord);
}

function closePhoneNowPlaying() {
  els["phone-now-playing-sheet"]?.classList.add("hidden");
}

function openPhoneMoreSheet() {
  els["phone-more-sheet"]?.classList.remove("hidden");
}

function closePhoneMoreSheet() {
  els["phone-more-sheet"]?.classList.add("hidden");
}

function renderHomePanel() {
  const state = getState();
  const surah = getSurahByNumber(state.last_surah);
  const reciter = getReciterById(state.last_reciter_id);

  if (els["home-hero-title"] && surah) {
    els["home-hero-title"].textContent = surah.name;
  }
  if (els["home-hero-sub"] && reciter) {
    els["home-hero-sub"].textContent = `${reciter.name} — ${reciter.readingTypeLabel || reciter.style}${reciter.eraLabel ? ` • ${reciter.eraLabel}` : ""}`;
  }

  renderReciterBioCarousel();
  renderPhoneHomeWidgets();
  renderTvHomeShelves();
  updateFridayBanner();
  if (!getWebGLGlassEngine()?.gl) {
    initLiquidGlassEngine();
  }
}

function buildGlassFolderCard({ name, badge, surahNumbers, canSave, canDelete, onPlay, onSave, onDelete }) {
  const folder = document.createElement("div");
  folder.className = "gf-folder";
  const topSurahs = (surahNumbers || []).slice(0, 3);
  const sheetCount = topSurahs.length;
  const sheetsHtml = topSurahs
    .map((num, idx) => {
      const sObj = getSurahByNumber(num);
      const slot = sheetCount <= 1 ? 0 : (idx / (sheetCount - 1)) * 2 - 1;
      const depth = sheetCount - 1 - idx;
      return `
        <button
          type="button"
          class="gf-sheet"
          data-sheet-surah="${num}"
          style="--gf-slot:${slot.toFixed(2)};--gf-depth:${depth};z-index:${idx + 1}"
          title="${sObj?.name || num}"
        >
          <span>${sObj?.name || `سورة ${toArabicDigits(num)}`}</span>
          <span class="gf-sheet-num">${toArabicDigits(num)}</span>
        </button>
      `;
    })
    .join("");

  folder.innerHTML = `
    <div class="gf-stage">
      <div class="gf-back"></div>
      <div class="gf-files">${sheetsHtml}</div>
      <div class="gf-front">
        <div class="gf-label">
          <div class="playlist-title">${name}</div>
          <div class="playlist-meta">${badge}</div>
        </div>
        <div class="gf-key-row">
          <button class="gf-key-btn pl-play-btn" type="button" data-tooltip="تشغيل القائمة">▶</button>
          ${
            canSave
              ? `<button class="gf-key-btn gf-key-btn--ghost pl-save-btn" type="button" data-tooltip="حفظ في قوائمي">+</button>`
              : ""
          }
          ${
            canDelete
              ? `<button class="gf-key-btn gf-key-btn--ghost pl-del-btn" type="button" data-tooltip="حذف القائمة">✕</button>`
              : ""
          }
        </div>
      </div>
    </div>
  `;

  folder.addEventListener("click", (e) => {
    const sheetBtn = e.target.closest("[data-sheet-surah]");
    if (sheetBtn) {
      e.stopPropagation();
      selectSurah(Number(sheetBtn.dataset.sheetSurah) || 1, true);
      return;
    }
    if (e.target.closest(".pl-play-btn") || e.target.closest(".pl-save-btn") || e.target.closest(".pl-del-btn")) {
      return;
    }
    folder.classList.toggle("is-open");
  });

  folder.querySelector(".pl-play-btn")?.addEventListener("click", (e) => {
    e.stopPropagation();
    onPlay?.();
  });
  folder.querySelector(".pl-save-btn")?.addEventListener("click", (e) => {
    e.stopPropagation();
    onSave?.();
  });
  folder.querySelector(".pl-del-btn")?.addEventListener("click", (e) => {
    e.stopPropagation();
    onDelete?.();
  });
  return folder;
}

function renderPlaylistsSidebar() {
  const state = getState();
  const fragment = document.createDocumentFragment();

  const createRow = document.createElement("div");
  createRow.className = "playlist-create-row";
  createRow.innerHTML = `
    <input id="sidebar-new-pl" class="search-input" type="text" placeholder="اسم مجلد قائمة جديدة..." />
    <button id="sidebar-add-pl" class="glass-pill glass-pill--cta" type="button" data-tooltip="إنشاء مجلد قائمة">+</button>
  `;
  fragment.appendChild(createRow);

  const presetHead = document.createElement("div");
  presetHead.className = "search-section-label";
  presetHead.textContent = "مجلدات التلاوات المختارة";
  fragment.appendChild(presetHead);

  for (const preset of PRESET_PLAYLISTS) {
    fragment.appendChild(
      buildGlassFolderCard({
        name: preset.name,
        badge: `${preset.badge} • ${toArabicDigits(preset.surahs.length)} سور`,
        surahNumbers: preset.surahs,
        canSave: true,
        canDelete: false,
        onPlay: () => {
          activePlaylistQueue = preset;
          selectSurah(preset.surahs[0], true);
          showToast(`تشغيل قائمة: ${preset.name}`);
        },
        onSave: () => {
          const created = createPlaylist(preset.name);
          if (created) {
            for (const s of preset.surahs) toggleSurahInPlaylist(created.id, s);
            renderSidebar();
            showToast(`تم حفظ «${preset.name}» في قوائمك`);
          }
        },
      })
    );
  }

  const userHead = document.createElement("div");
  userHead.className = "search-section-label";
  userHead.textContent = "مجلداتك المحفوظة";
  fragment.appendChild(userHead);

  if (!state.playlists.length) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.textContent = "لا توجد مجلدات بعد — أنشئ قائمتك الأولى";
    fragment.appendChild(empty);
  } else {
    for (const pl of state.playlists) {
      fragment.appendChild(
        buildGlassFolderCard({
          name: pl.name,
          badge: `${toArabicDigits(pl.surahs.length)} سور محفوظة`,
          surahNumbers: pl.surahs,
          canSave: false,
          canDelete: true,
          onPlay: () => {
            if (!pl.surahs.length) {
              showToast("أضف سورًا إلى هذا المجلد أولًا");
              return;
            }
            activePlaylistQueue = pl;
            selectSurah(pl.surahs[0], true);
            showToast(`تشغيل مجلد: ${pl.name}`);
          },
          onDelete: () => {
            if (activePlaylistQueue?.id === pl.id) activePlaylistQueue = null;
            deletePlaylist(pl.id);
            renderSidebar();
            showToast(`تم حذف ${pl.name}`);
          },
        })
      );
    }
  }

  els["surah-list"].replaceChildren(fragment);

  const input = document.getElementById("sidebar-new-pl");
  const addBtn = document.getElementById("sidebar-add-pl");
  addBtn?.addEventListener("click", () => {
    const created = createPlaylist(input?.value || "");
    if (created) {
      renderSidebar();
      showToast(`تم إنشاء مجلد: ${created.name}`);
    }
  });
}

function renderSidebar() {
  if (activeTab === "playlists" && !searchQuery.trim()) {
    renderPlaylistsSidebar();
    return;
  }

  const state = getState();
  const normalizedQuery = normalizeArabic(searchQuery);

  const filtered = surahs.filter((surah) => {
    if (activeTab === "favorites" && !state.favorites.includes(surah.n)) return false;
    if (!normalizedQuery) return true;
    return (
      normalizeArabic(surah.name).includes(normalizedQuery) ||
      String(surah.n) === normalizedQuery ||
      toArabicDigits(surah.n).includes(normalizedQuery)
    );
  });

  const ayahHits = normalizedQuery.length >= 2 ? searchAyahs(searchQuery, 20) : [];

  if (filtered.length === 0 && ayahHits.length === 0) {
    const emptyMsg =
      activeTab === "favorites" && !normalizedQuery
        ? "المفضلة فارغة بعد — اضغط ♡ بجانب أي سورة لحفظها هنا"
        : `لا توجد نتائج مطابقة لـ «${searchQuery.trim()}»`;
    els["surah-list"].innerHTML = `<div class="empty-state">${emptyMsg}</div>`;
    return;
  }

  const fragment = document.createDocumentFragment();
  if (filtered.length > 0) {
    if (ayahHits.length > 0) {
      const label = document.createElement("div");
      label.className = "search-section-label";
      label.textContent = "السور";
      fragment.appendChild(label);
    }
    for (const surah of filtered) {
      const item = document.createElement("button");
      item.type = "button";
      item.className = `surah-item${surah.n === state.last_surah ? " active" : ""}`;
      item.setAttribute("role", "listitem");

      const isFav = state.favorites.includes(surah.n);
      const isCached = player?.isSurahCached(surah.n);

      item.innerHTML = `
        <span class="surah-item-main">
          <span class="surah-num-badge">${toArabicDigits(surah.n)}</span>
          <span class="surah-meta">
            <span class="surah-name-ar">${surah.name}</span>
            <span class="surah-sub">${formatRevelationType(surah.type)} • ${toArabicDigits(surah.ayahs.length)} آية</span>
          </span>
        </span>
        <span class="surah-badges">
          ${isCached ? '<span class="badge-dot is-cached" title="محفوظة أوفلاين"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4"><path d="M20 6 9 17l-5-5"/></svg></span>' : ""}
          ${isFav ? '<span class="badge-dot is-fav" title="في المفضلة"><svg viewBox="0 0 24 24" fill="currentColor"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg></span>' : ""}
        </span>
      `;
      item.addEventListener("click", () => {
        activePlaylistQueue = null;
        const isPlayingAudio = player && !player.audio.paused && !radio?.active;
        if (isPlayingAudio) {
          browseSurahInReader(surah.n);
          switchWorkspaceMode("reader");
        } else {
          selectSurah(surah.n, false);
        }
      });
      fragment.appendChild(item);
    }
  }

  if (ayahHits.length > 0) {
    const label = document.createElement("div");
    label.className = "search-section-label";
    label.textContent = `الآيات (${toArabicDigits(ayahHits.length)})`;
    fragment.appendChild(label);

    for (const hit of ayahHits) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ayah-search-item";
      btn.innerHTML = `
        <span class="ayah-search-head">${hit.surahName} • آية ${toArabicDigits(hit.ayahNumber)}</span>
        <span class="ayah-search-text">${hit.text}</span>
      `;
      btn.addEventListener("click", async () => {
        await browseSurahInReader(hit.surahNumber);
        switchWorkspaceMode("reader");
        const entry = ayahElementsMap.get(hit.ayahNumber);
        entry?.unit.scrollIntoView({ behavior: "smooth", block: "center" });
        updateReaderReturnButton();
      });
      fragment.appendChild(btn);
    }
  }

  els["surah-list"].replaceChildren(fragment);
}

function isAyahElementVisible(unit) {
  const scrollBox = els["reader-scroll"];
  if (!scrollBox || !unit) return false;
  const sr = scrollBox.getBoundingClientRect();
  const er = unit.getBoundingClientRect();
  return er.bottom >= sr.top + 16 && er.top <= sr.bottom - 16;
}

function updateReaderReturnButton() {
  const btn = els["reader-return-btn"];
  if (!btn) return;
  const state = getState();
  const isPlayingOrPausedTrack = Boolean(state.last_surah);
  if (!isPlayingOrPausedTrack || radio?.active) {
    btn.classList.add("hidden");
    return;
  }
  const viewingOtherSurah = readerSurah !== state.last_surah;
  const activeNum = lastActiveAyah || 1;
  const activeUnit = ayahElementsMap.get(activeNum)?.unit;
  const offScreen = viewingOtherSurah || !activeUnit || !isAyahElementVisible(activeUnit);
  btn.classList.toggle("hidden", !offScreen);
}

function browseSurahInReader(surahNum) {
  readerSurah = Math.max(1, Math.min(114, surahNum));
  renderReader();
  updateReaderReturnButton();
}

function renderReader() {
  if (els["reader-panel"]?.classList.contains("hidden")) {
    ayahElementsMap.clear();
    els["ayahs-flow"]?.replaceChildren();
    return;
  }
  const state = getState();
  const surah = getSurahByNumber(readerSurah || state.last_surah);
  if (!surah) return;

  els["reader-surah-title"].textContent = surah.name;
  els["reader-surah-meta"].textContent = `${formatRevelationType(surah.type)} • ${toArabicDigits(surah.ayahs.length)} آيات • الجزء ${toArabicDigits(surah.ayahs[0]?.j || 1)}`;

  const showBismillah = surah.n !== 1 && surah.n !== 9;
  els["bismillah-banner"].classList.toggle("hidden", !showBismillah);
  els["ayahs-flow"].classList.toggle("verse-mode", verseMode);
  els["view-mode-label"].textContent = verseMode ? "آية بآية" : "صفحة متصلة";
  els["reader-fav-btn"].classList.toggle("active", state.favorites.includes(surah.n));

  ayahElementsMap = new Map();
  const matchesAudioSurah = surah.n === state.last_surah;
  if (!matchesAudioSurah) {
    // Keep lastActiveAyah/Word intact for playing track while rendering browsed surah cleanly
  }

  const fragment = document.createDocumentFragment();
  for (const ayah of surah.ayahs) {
    const unit = document.createElement("span");
    const isPlayingHere = matchesAudioSurah && ayah.n === lastActiveAyah;
    unit.className = `ayah-unit${isPlayingHere ? " is-current-ayah" : ""}`;
    unit.dataset.ayah = String(ayah.n);

    const textWrap = document.createElement("span");
    const tokens = tokenizeAyahWords(formatAyahText(surah.n, ayah));
    const wordMap = new Map();

    tokens.forEach((tok, idx) => {
      const span = document.createElement("span");
      if (tok.wordIndex !== null) {
        span.className = `ayah-word${isPlayingHere && tok.wordIndex === lastActiveWord ? " is-active-word" : ""}`;
        span.dataset.word = String(tok.wordIndex);
        wordMap.set(tok.wordIndex, span);
      }
      const suffix = idx < tokens.length - 1 ? " " : verseMode ? "" : "\u00A0";
      span.textContent = `${tok.text}${suffix}`;
      textWrap.appendChild(span);
    });

    const marker = document.createElement("span");
    marker.className = "ayah-marker";
    marker.textContent = `﴿${toArabicDigits(ayah.n)}﴾`;

    unit.append(textWrap, marker);
    unit.addEventListener("click", () => openTafsirForAyah(surah.n, ayah));

    ayahElementsMap.set(ayah.n, { unit, wordMap });
    fragment.appendChild(unit);
  }

  els["ayahs-flow"].classList.toggle("has-active-sync", matchesAudioSurah && lastActiveAyah !== null);
  els["ayahs-flow"].replaceChildren(fragment);
  els["reader-scroll"].scrollTop = 0;
  els["reader-prev-btn"].disabled = surah.n <= 1;
  els["reader-next-btn"].disabled = surah.n >= 114;
  updateReaderReturnButton();
}

function highlightSyncedAyah(ayahNum, wordNum, forceScroll = false, segMaxWord = 0) {
  const flowEl = els["ayahs-flow"];
  const playingSurah = getState().last_surah;
  const readerShowsPlayingSurah = readerSurah === playingSurah;

  let mappedWord = wordNum;
  if (mappedWord !== null && ayahNum > 0 && segMaxWord > 0) {
    const surahObj = getSurahByNumber(playingSurah);
    const ayahObj = surahObj?.ayahs.find((a) => a.n === ayahNum);
    if (ayahObj) {
      const tokenWords = tokenizeAyahWords(formatAyahText(surahObj.n, ayahObj)).filter((t) => t.wordIndex !== null);
      if (tokenWords.length > 0 && segMaxWord !== tokenWords.length) {
        mappedWord = Math.max(1, Math.min(tokenWords.length, Math.ceil((mappedWord / segMaxWord) * tokenWords.length)));
      }
    }
  }

  if (flowEl && readerShowsPlayingSurah) {
    flowEl.classList.toggle("has-active-sync", ayahNum !== null);
  }

  if (lastActiveAyah !== ayahNum) {
    if (lastActiveAyah !== null && readerShowsPlayingSurah) {
      const prevEntry = ayahElementsMap.get(lastActiveAyah);
      prevEntry?.unit.classList.remove("is-current-ayah");
      if (lastActiveWord !== null) {
        prevEntry?.wordMap.get(lastActiveWord)?.classList.remove("is-active-word");
      }
    }
    lastActiveWord = null;
    lastActiveAyah = ayahNum;

    if (ayahNum !== null) {
      if (ayahNum === 0) {
        if (getState().show_subtitle_ayah && !activeDockPopover) {
          els["ayah-subtitle-bar"].textContent = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
          els["ayah-subtitle-bar"].classList.remove("hidden");
        }
      } else {
        if (readerShowsPlayingSurah) {
          const curEntry = ayahElementsMap.get(ayahNum);
          if (curEntry) {
            curEntry.unit.classList.add("is-current-ayah");
            if (forceScroll) {
              curEntry.unit.scrollIntoView({ behavior: "smooth", block: "center" });
            }
          }
        }
        const surah = getSurahByNumber(playingSurah);
        const ayahObj = surah?.ayahs.find((a) => a.n === ayahNum);
        if (ayahObj && getState().show_subtitle_ayah && !activeDockPopover) {
          els["ayah-subtitle-bar"].textContent = `${formatAyahText(surah.n, ayahObj)} ﴿${toArabicDigits(ayahObj.n)}﴾`;
          els["ayah-subtitle-bar"].classList.remove("hidden");
        }
      }
    }
  }

  if (lastActiveWord !== mappedWord) {
    if (lastActiveAyah !== null && lastActiveWord !== null && readerShowsPlayingSurah) {
      ayahElementsMap
        .get(lastActiveAyah)
        ?.wordMap.get(lastActiveWord)
        ?.classList.remove("is-active-word");
    }
    lastActiveWord = mappedWord;
    if (ayahNum > 0 && mappedWord !== null && readerShowsPlayingSurah) {
      ayahElementsMap
        .get(ayahNum)
        ?.wordMap.get(mappedWord)
        ?.classList.add("is-active-word");
    }
  }

  updateReaderReturnButton();
  mushaf3d?.highlightActiveAyah?.(playingSurah, ayahNum);
  updateLiveAyahStages(ayahNum, mappedWord);

  if (els["app-shell"]?.classList.contains("zen-mode")) {
    updateFullscreenAyahDisplay(ayahNum, mappedWord);
  }
  publishNotchSync(false);
}

function updateSyncStatusPill(mode) {
  const label = getSyncModeLabel(mode);
  const pills = [els["sync-status-pill"], els["phone-np-sync-pill"], els["tv-np-sync-pill"]].filter(Boolean);
  for (const pill of pills) {
    if (label) {
      pill.textContent = label;
      pill.classList.remove("hidden");
    } else {
      pill.classList.add("hidden");
    }
  }
}

async function openTafsirForAyah(surahNum, ayah) {
  activeTafsirTarget = { surahNum, ayahNum: ayah.n };
  const surah = getSurahByNumber(surahNum);
  const state = getState();
  els["tafsir-modal-title"].textContent = `${surah.name} — آية ${toArabicDigits(ayah.n)}`;
  els["tafsir-ayah-text"].textContent = `${formatAyahText(surahNum, ayah)} ﴿${toArabicDigits(ayah.n)}﴾`;
  els["tafsir-body"].textContent = "جاري تحميل التفسير الميسر...";

  const bmKey = `${surahNum}:${ayah.n}`;
  const isBookmarked = (state.bookmarks || []).some((b) =>
    typeof b === "string"
      ? b === bmKey
      : Number(b.surah) === surahNum && Number(b.ayah) === ayah.n
  );
  if (els["tafsir-bookmark-btn"]) {
    els["tafsir-bookmark-btn"].textContent = isBookmarked ? "إزالة العلامة ★" : "إضافة علامة مرجعية ☆";
    els["tafsir-bookmark-btn"].classList.toggle("active", isBookmarked);
  }

  const sameSurah = surahNum === state.last_surah;
  const startMs = sameSurah ? player?.getAyahStartMs(ayah.n) : null;
  els["tafsir-play-from-btn"].classList.toggle("hidden", sameSurah && startMs === null);

  els["tafsir-modal"].classList.remove("hidden");

  if (!tafsirCache.has(surahNum) && invoke) {
    try {
      const list = await invoke("fetch_surah_tafsir", { surah: surahNum });
      tafsirCache.set(surahNum, list);
    } catch {
      els["tafsir-body"].textContent = "تعذر تحميل التفسير حاليًا (يحتاج اتصالًا بالإنترنت أول مرة).";
      return;
    }
  }

  const list = tafsirCache.get(surahNum) || [];
  const found = list.find((x) => Number(x.n) === ayah.n);
  els["tafsir-body"].textContent = found?.t || "التفسير غير متوفر لهذه الآية.";
}

let latestAvailableUpdate = null;

function openExternalReleaseUrl(url) {
  if (!url || !url.startsWith("https://github.com/TITNsenpai/uns/")) return;
  if (window.__UNS_TARGET__ === "linux" && invoke) {
    invoke("open_external_url", { url }).catch(() => window.open(url, "_blank", "noopener,noreferrer"));
    return;
  }
  const isAndroidHost =
    window.location.hostname === "uns.local" ||
    window.__UNS_ANDROID_APP__ === true ||
    window.__UNS_ANDROID_TV__ === true;
  if (isAndroidHost) {
    window.location.href = url;
  } else {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

function renderUpdateUI(updateInfo, statusText = null) {
  latestAvailableUpdate = updateInfo || null;
  const banner = document.getElementById("app-update-banner");
  const bannerText = document.getElementById("update-banner-text");
  const settingsStatus = document.getElementById("settings-update-status");
  const settingsDlBtn = document.getElementById("settings-download-update-btn");

  if (updateInfo) {
    const showBanner = !isUpdateDismissed(updateInfo.version);
    banner?.classList.toggle("hidden", !showBanner);
    if (bannerText) {
      bannerText.textContent = `تحديث جديد متاح • أُنس ${updateInfo.tagName}`;
    }
    if (settingsStatus) {
      settingsStatus.textContent = `متاح الآن ${updateInfo.tagName} — ${updateInfo.notesSummary}`;
    }
    settingsDlBtn?.classList.remove("hidden");
  } else {
    banner?.classList.add("hidden");
    settingsDlBtn?.classList.add("hidden");
    if (settingsStatus && statusText) {
      settingsStatus.textContent = statusText;
    }
  }
}

async function runAppUpdateCheck(force = false) {
  const locked = getLockedAppTarget();
  const dc = detectDeviceClass();
  const platform =
    locked ||
    (dc === "tv"
      ? "tv"
      : dc === "phone"
        ? "mobile"
        : dc === "tablet"
          ? "tablet"
          : window.__UNS_ANDROID_APP__
            ? "mobile"
            : "web");
  const settingsStatus = document.getElementById("settings-update-status");
  if (force && settingsStatus) {
    settingsStatus.textContent = "جاري التحقق من أحدث إصدار على GitHub...";
  }
  const res = await checkForAppUpdate({ force, platform });
  if (res.ok && res.update) {
    if (force) clearDismissedUpdate();
    renderUpdateUI(res.update);
    if (force) showToast(`يتوفر تحديث جديد لأُنس (${res.update.tagName})`);
  } else if (res.ok) {
    renderUpdateUI(null, `أنت على أحدث إصدار (v${APP_VERSION}) ✓`);
    if (force) showToast("أنت على أحدث إصدار من أُنس ✓");
  } else if (force) {
    renderUpdateUI(null, "تعذر التحقق — تأكد من اتصال الإنترنت");
    showToast("تعذر التحقق من التحديثات — تأكد من الاتصال بالإنترنت");
  }
}

function updateMediaSessionMetadata(title, artist, artworkUrl) {
  if (!("mediaSession" in navigator) || typeof MediaMetadata === "undefined") return;
  try {
    navigator.mediaSession.metadata = new MediaMetadata({
      title: title || "أُنس",
      artist: artist || "القرآن الكريم",
      album: "أُنس | Uns",
      artwork: artworkUrl ? [{ src: artworkUrl, sizes: "512x512", type: "image/jpeg" }] : [],
    });
  } catch {
    // ignore WebView metadata limitations
  }
}

function bindMediaSessionHandlers() {
  if (!("mediaSession" in navigator)) return;
  const safeSet = (action, fn) => {
    try {
      navigator.mediaSession.setActionHandler(action, fn);
    } catch {
      // unsupported action on platform
    }
  };
  safeSet("play", () => { if (player?.audio?.paused) player.togglePlayPause(); });
  safeSet("pause", () => { if (radio?.active) radio.stop(); else if (!player?.audio?.paused) player.togglePlayPause(); });
  safeSet("previoustrack", () => { const c = getState().last_surah || 1; selectSurah(c > 1 ? c - 1 : 114, true); });
  safeSet("nexttrack", () => { const c = getState().last_surah || 1; selectSurah(c < 114 ? c + 1 : 1, true); });
  safeSet("seekbackward", () => { if (player?.audio) player.audio.currentTime = Math.max(0, player.audio.currentTime - 10); });
  safeSet("seekforward", () => { if (player?.audio && Number.isFinite(player.audio.duration)) player.audio.currentTime = Math.min(player.audio.duration, player.audio.currentTime + 10); });
}

function renderPlayerMetadata() {
  const state = getState();
  const reciter = getReciterById(state.last_reciter_id);
  const prof = getReciterProfile(reciter);

  if (els["topbar-reciter-avatar"]) {
    els["topbar-reciter-avatar"].src = prof.avatarUrl;
    els["topbar-reciter-avatar"].onerror = () => { els["topbar-reciter-avatar"].src = prof.fallbackAvatar; };
  }
  if (els["player-reciter-avatar"]) {
    els["player-reciter-avatar"].src = prof.avatarUrl;
    els["player-reciter-avatar"].onerror = () => { els["player-reciter-avatar"].src = prof.fallbackAvatar; };
  }

  if (radio?.active) {
    els["player-surah-num"].textContent = "مباشر";
    els["player-surah-name"].textContent = "إذاعة القرآن الكريم — القاهرة";
    els["player-reciter-name"].textContent = radio.isPlaying
      ? "بث مباشر على الهواء الآن"
      : "جاري الاتصال بالبث المباشر...";
    els["time-elapsed"].textContent = "LIVE";
    els["time-remaining"].textContent = "القاهرة";
    els["seek-slider"].value = "100";
    els["player-card"].classList.add("is-radio-mode");
    updatePhonePlayerSync();
    updateMediaSessionMetadata("إذاعة القرآن الكريم — القاهرة", "بث مباشر على الهواء", prof.avatarUrl);
    renderTvNowPlaying();
    renderTvHomeShelves();
    return;
  }

  els["player-card"].classList.remove("is-radio-mode");
  const surah = getSurahByNumber(state.last_surah);

  if (surah) {
    els["player-surah-num"].textContent = toArabicDigits(surah.n);
    els["player-surah-name"].textContent = surah.name;
  }

  els["topbar-reciter-name"].textContent = reciter.eraLabel
    ? `${reciter.name} (${reciter.eraLabel})`
    : reciter.name;
  els["player-reciter-name"].textContent = reciter.name;
  els["speed-label"].textContent = `${state.speed || 1}x`;

  renderReciterStylesBar(reciter);
  renderHomePanel();
  updatePhonePlayerSync();
  updateMediaSessionMetadata(surah?.name || "القرآن الكريم", reciter?.name || "أُنس", prof.avatarUrl);
  renderTvNowPlaying();
  updateCacheButtonState();
  updateRepeatButtonState();
  publishNotchSync(true);
}

function closeAllDockPopovers() {
  activeDockPopover = null;
  els["reciter-styles-popover"]?.classList.add("hidden");
  els["surah-picker-popover"]?.classList.add("hidden");
  els["ambient-popover"]?.classList.add("hidden");
  els["sleep-popover"]?.classList.add("hidden");
  els["download-popover"]?.classList.add("hidden");
  els["app-shell"]?.classList.remove("has-dock-popover");
}

function openDockPopover(kind) {
  if (activeDockPopover === kind) {
    sfx.close();
    closeAllDockPopovers();
    return;
  }
  closeAllDockPopovers();
  activeDockPopover = kind;
  sfx.open();
  els["app-shell"]?.classList.add("has-dock-popover");
  if (kind === "styles") els["reciter-styles-popover"]?.classList.remove("hidden");
  if (kind === "surahs") {
    renderDockSurahPicker();
    els["surah-picker-popover"]?.classList.remove("hidden");
    setTimeout(() => els["dock-surah-search"]?.focus(), 40);
  }
  if (kind === "ambient") {
    renderAmbientPopover();
    els["ambient-popover"]?.classList.remove("hidden");
  }
  if (kind === "sleep") {
    updateSleepPopoverStatus();
    els["sleep-popover"]?.classList.remove("hidden");
  }
  if (kind === "download") {
    renderDownloadPopover();
    els["download-popover"]?.classList.remove("hidden");
  }
}

function renderDockSurahPicker() {
  const grid = els["dock-surah-grid"];
  if (!grid) return;
  const curSurah = getState().last_surah;
  const q = normalizeArabic(dockSurahQuery);
  const items = surahs.filter(
    (s) => !q || normalizeArabic(s.name).includes(q) || String(s.n) === q || toArabicDigits(s.n).includes(q)
  );
  const frag = document.createDocumentFragment();
  for (const s of items) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `dock-surah-chip${s.n === curSurah ? " active" : ""}`;
    btn.innerHTML = `<span>${toArabicDigits(s.n)}.</span><span>${s.name.replace("سُورَةُ ", "")}</span>`;
    btn.addEventListener("click", async () => {
      closeAllDockPopovers();
      await selectSurah(s.n, true);
    });
    frag.appendChild(btn);
  }
  grid.replaceChildren(frag);
}

function renderAmbientPopover() {
  const grid = els["ambient-cards-grid"];
  if (!grid) return;
  const frag = document.createDocumentFragment();
  let anyActive = false;
  for (const t of AMBIENT_TRACKS) {
    const lvl = ambient.levels[t.id] || 0;
    if (lvl > 0.01) anyActive = true;
    const card = document.createElement("div");
    card.className = `ambient-card${lvl > 0.01 ? " is-active" : ""}`;
    card.innerHTML = `
      <div class="ambient-card-top">
        <span>${t.label}</span>
        <span class="ambient-val">${Math.round(lvl * 100)}%</span>
      </div>
      <input class="liquid-slider" type="range" min="0" max="1" step="0.02" value="${lvl}" aria-label="${t.label}" />
    `;
    const slider = card.querySelector("input");
    const valEl = card.querySelector(".ambient-val");
    syncSliderFill(slider);
    slider.addEventListener("input", (e) => {
      const v = Number(e.target.value);
      ambient.setLevel(t.id, v);
      valEl.textContent = `${Math.round(v * 100)}%`;
      card.classList.toggle("is-active", v > 0.01);
      els["ambient-popover-btn"]?.classList.toggle("active", ambient.isAnyActive());
    });
    frag.appendChild(card);
  }
  grid.replaceChildren(frag);
  els["ambient-popover-btn"]?.classList.toggle("active", anyActive);
}

function updateSleepPopoverStatus() {
  if (!els["sleep-status-sub"]) return;
  if (player?.stopAfterSurah) {
    els["sleep-status-sub"].textContent = "سيتوقف عند نهاية هذه السورة";
  } else if (player?.sleepEndAt > Date.now()) {
    const mins = Math.max(1, Math.ceil((player.sleepEndAt - Date.now()) / 60000));
    els["sleep-status-sub"].textContent = `يتوقف بتلاشي هادئ خلال ${toArabicDigits(mins)} د`;
  } else {
    els["sleep-status-sub"].textContent = "التلاوة والأصوات تهدأ تدريجيًا قبل الإيقاف";
  }
  els["sleep-end-surah-btn"]?.classList.toggle("active", Boolean(player?.stopAfterSurah));
}

function renderReciterStylesBar(reciter) {
  const bar = els["reciter-styles-bar"];
  const triggerBtn = els["reciter-style-trigger-btn"];
  const triggerLabel = els["reciter-style-trigger-label"];
  if (!bar) return;

  const variants = getReciterVariants(reciter.id);
  if (triggerLabel) {
    triggerLabel.textContent = getVariantShortLabel(reciter);
  }

  if (variants.length <= 1) {
    bar.classList.add("hidden");
    bar.replaceChildren();
    triggerBtn?.classList.add("hidden");
    els["reciter-styles-popover"]?.classList.add("hidden");
    return;
  }

  triggerBtn?.classList.remove("hidden");
  bar.classList.remove("hidden");
  const fragment = document.createDocumentFragment();
  const label = document.createElement("span");
  label.className = "reciter-styles-label";
  label.textContent = `أنواع قراءة ${reciter.name} (${toArabicDigits(variants.length)}):`;
  fragment.appendChild(label);

  for (const variant of variants) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = `variant-chip${variant.id === reciter.id ? " active" : ""}`;
    chip.textContent = getVariantShortLabel(variant);
    chip.title = `${variant.readingTypeLabel || ""} — ${variant.style}${variant.eraLabel ? ` (${variant.eraLabel})` : ""}`;
    chip.addEventListener("click", () => {
      closeAllDockPopovers();
      if (variant.id !== getState().last_reciter_id) {
        selectReciter(variant.id, !player.audio.paused && !radio?.active);
      }
    });
    fragment.appendChild(chip);
  }

  bar.replaceChildren(fragment);
}

function formatBytesMb(bytes) {
  if (!bytes || bytes <= 0) return "0 MB";
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function updateCacheButtonState(progress = null, meta = null) {
  const state = getState();
  const dlInfo = player?.getDownloadInfo(state.last_reciter_id, state.last_surah);
  const effectiveStatus = meta?.status || dlInfo?.status || null;
  const effProg = progress !== null ? progress : dlInfo?.progress ?? null;
  const isCached = player?.isSurahCached(state.last_surah);
  const badge = els["cache-progress-badge"];

  if (effectiveStatus === "downloading" || (effProg !== null && effProg < 1 && effectiveStatus !== "cancelled" && effectiveStatus !== "paused")) {
    const pct = Math.max(1, Math.round((effProg || 0) * 100));
    els["cache-audio-label"].textContent = `جاري التحميل ${pct}%`;
    els["cache-audio-btn"]?.classList.remove("active");
    if (badge) {
      badge.textContent = `${toArabicDigits(pct)}%`;
      badge.classList.remove("hidden");
    }
    return;
  }
  if (effectiveStatus === "paused") {
    els["cache-audio-label"].textContent = "متوقف مؤقتًا";
    els["cache-audio-btn"]?.classList.remove("active");
    if (badge) {
      badge.textContent = "⏸";
      badge.classList.remove("hidden");
    }
    return;
  }
  if (badge) badge.classList.add("hidden");
  els["cache-audio-label"].textContent = isCached ? "محفوظة ✓" : "أوفلاين";
  els["cache-audio-btn"]?.classList.toggle("active", Boolean(isCached));
}

async function renderDownloadPopover() {
  if (!els["download-popover"]) return;
  const state = getState();
  const reciter = getReciterById(state.last_reciter_id);
  const curSurah = getSurahByNumber(state.last_surah);

  if (els["dl-dir-path-pill"] && player) {
    const dirInfo = await player.getDownloadDirectory().catch(() => null);
    if (dirInfo?.path) {
      els["dl-dir-path-pill"].textContent = dirInfo.path;
      els["dl-dir-path-pill"].title = dirInfo.path;
    }
  }

  const runAction = async (rec, sNum, action) => {
    try {
      if (action === "start" || action === "resume") {
        await player.startOrResumeDownload(rec, sNum);
        renderSidebar();
        updateCacheButtonState();
        renderDownloadPopover();
        showToast(`تم حفظ ${getSurahByNumber(sNum)?.name || ""} للاستماع بدون إنترنت`);
      } else if (action === "pause") {
        await player.pauseDownload(rec.id, sNum);
        updateCacheButtonState();
        renderDownloadPopover();
      } else if (action === "cancel") {
        await player.cancelDownload(rec.id, sNum);
        updateCacheButtonState();
        renderDownloadPopover();
      } else if (action === "delete") {
        await player.deleteCachedSurah(rec.id, sNum);
        renderSidebar();
        updateCacheButtonState();
        renderDownloadPopover();
        showToast("تم حذف السورة المحفوظة");
      }
    } catch (err) {
      const m = String(err || "");
      if (!m.includes("paused") && !m.includes("cancelled")) showToast(m);
      updateCacheButtonState();
      renderDownloadPopover();
    }
  };

  if (els["dl-current-box"] && reciter && curSurah) {
    const info = player?.getDownloadInfo(reciter.id, curSurah.n);
    const isCached = player?.isSurahCached(curSurah.n);
    const pct = info ? Math.round((info.progress || 0) * 100) : isCached ? 100 : 0;
    const sizeInfo = info?.totalBytes
      ? `${formatBytesMb(info.downloadedBytes)} / ${formatBytesMb(info.totalBytes)} (${toArabicDigits(pct)}%)`
      : info?.status === "downloading"
        ? `جاري التحميل ${toArabicDigits(pct)}%`
        : info?.status === "paused"
          ? `متوقف مؤقتًا • ${toArabicDigits(pct)}%`
          : isCached
            ? "محفوظة كاملة أوفلاين ✓"
            : "جاهزة للتحميل الفوري";

    let btnsHtml = `<button id="dl-cur-start" class="glass-pill glass-pill--cta" type="button">⬇ تحميل الآن</button>`;
    if (info?.status === "downloading") {
      btnsHtml = `
        <button id="dl-cur-pause" class="glass-pill" type="button">⏸ إيقاف مؤقت</button>
        <button id="dl-cur-cancel" class="glass-pill" type="button">✕ إلغاء</button>
      `;
    } else if (info?.status === "paused") {
      btnsHtml = `
        <button id="dl-cur-resume" class="glass-pill glass-pill--cta" type="button">▶ استئناف</button>
        <button id="dl-cur-cancel" class="glass-pill" type="button">✕ إلغاء</button>
      `;
    } else if (isCached) {
      btnsHtml = `<button id="dl-cur-delete" class="glass-pill" type="button">حذف النسخة</button>`;
    }

    els["dl-current-box"].innerHTML = `
      <div class="dl-row-top">
        <div>
          <div style="font-weight:700;font-size:0.86rem;">${curSurah.name} — ${reciter.name}</div>
          <div class="brand-subtitle">${sizeInfo}</div>
        </div>
        <div class="topbar-group">${btnsHtml}</div>
      </div>
      <div class="dl-progress-track"><div class="dl-progress-fill" style="width:${pct}%"></div></div>
    `;

    document.getElementById("dl-cur-start")?.addEventListener("click", () => runAction(reciter, curSurah.n, "start"));
    document.getElementById("dl-cur-pause")?.addEventListener("click", () => runAction(reciter, curSurah.n, "pause"));
    document.getElementById("dl-cur-resume")?.addEventListener("click", () => runAction(reciter, curSurah.n, "resume"));
    document.getElementById("dl-cur-cancel")?.addEventListener("click", () => runAction(reciter, curSurah.n, "cancel"));
    document.getElementById("dl-cur-delete")?.addEventListener("click", () => runAction(reciter, curSurah.n, "delete"));
  }

  if (els["dl-surah-list"] && reciter) {
    const q = normalizeArabic(dlSurahQuery);
    const availableNums = Array.isArray(reciter.surahs) && reciter.surahs.length ? reciter.surahs : surahs.map((s) => s.n);
    const list = surahs
      .filter((s) => availableNums.includes(s.n))
      .filter((s) => !q || normalizeArabic(s.name).includes(q) || String(s.n) === q || toArabicDigits(s.n).includes(q))
      .slice(0, q ? 114 : 36);

    const frag = document.createDocumentFragment();
    for (const s of list) {
      const info = player?.getDownloadInfo(reciter.id, s.n);
      const isCached = player?.isSurahCached(s.n);
      const pct = info ? Math.round((info.progress || 0) * 100) : isCached ? 100 : 0;
      const row = document.createElement("div");
      row.className = "dl-surah-row";
      let actBtn = `<button class="glass-pill dl-row-act" data-act="start" type="button">⬇ تحميل</button>`;
      if (info?.status === "downloading") {
        actBtn = `
          <button class="glass-pill dl-row-act" data-act="pause" type="button">⏸ إيقاف</button>
          <button class="glass-pill dl-row-act" data-act="cancel" type="button">✕</button>
        `;
      } else if (info?.status === "paused") {
        actBtn = `
          <button class="glass-pill glass-pill--cta dl-row-act" data-act="resume" type="button">▶ استئناف</button>
          <button class="glass-pill dl-row-act" data-act="cancel" type="button">✕</button>
        `;
      } else if (isCached) {
        actBtn = `<button class="glass-pill active dl-row-act" data-act="delete" type="button">✓ محفوظة</button>`;
      }
      row.innerHTML = `
        <div class="dl-row-top">
          <span style="font-size:0.8rem;font-weight:600;">${toArabicDigits(s.n)}. ${s.name} ${info ? `(${toArabicDigits(pct)}%)` : ""}</span>
          <div class="topbar-group">${actBtn}</div>
        </div>
        ${info ? `<div class="dl-progress-track"><div class="dl-progress-fill" style="width:${pct}%"></div></div>` : ""}
      `;
      row.querySelectorAll(".dl-row-act").forEach((b) => {
        b.addEventListener("click", () => runAction(reciter, s.n, b.dataset.act));
      });
      frag.appendChild(row);
    }
    els["dl-surah-list"].replaceChildren(frag);
  }
}

function updateRepeatButtonState() {
  const mode = getState().repeat_mode;
  const btn = els["repeat-btn"];
  btn.classList.toggle("active", mode !== "none");
  btn.title =
    mode === "surah"
      ? "تكرار السورة الحالية"
      : mode === "auto_next"
        ? "الانتقال التلقائي للسورة التالية"
        : "التشغيل المتواصل متوقف";
}

function closeRecitersModal() {
  els["reciter-modal"]?.classList.add("hidden");
  els["reciter-list"]?.replaceChildren();
}

function closeSettingsModal() {
  els["settings-modal"]?.classList.add("hidden");
  // Release decoded background gallery thumbnails when modal closes to trim renderer memory.
  els["bg-grid"]?.replaceChildren();
}

function openHelpModal(tab = "about") {
  els["help-modal"]?.classList.remove("hidden");
  document.querySelectorAll("[data-help-tab]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.helpTab === tab);
  });
  document.querySelectorAll("[data-help-panel]").forEach((panel) => {
    panel.classList.toggle("hidden", panel.dataset.helpPanel !== tab);
  });
  sfx.open?.();
}

function closeHelpModal() {
  els["help-modal"]?.classList.add("hidden");
}

function renderRecitersModal() {
  const state = getState();
  const all = getAllReciters();
  const q = normalizeArabic(reciterSearchQuery);

  // Render quick switcher strip for the currently active reciter's reading types
  const strip = els["current-reciter-variants"];
  if (strip) {
    const curReciter = getReciterById(state.last_reciter_id);
    const curVariants = curReciter ? getReciterVariants(curReciter.id) : [];
    if (curVariants.length > 1) {
      strip.classList.remove("hidden");
      const sFrag = document.createDocumentFragment();
      const head = document.createElement("span");
      head.className = "reciter-styles-label";
      head.textContent = `أنواع قراءة ${curReciter.name} (${toArabicDigits(curVariants.length)}):`;
      sFrag.appendChild(head);
      for (const v of curVariants) {
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = `variant-chip${v.id === curReciter.id ? " active" : ""}`;
        chip.textContent = getVariantShortLabel(v);
        chip.title = `${v.readingTypeLabel} — ${v.style}`;
        chip.addEventListener("click", async () => {
          await selectReciter(v.id);
        });
        sFrag.appendChild(chip);
      }
      strip.replaceChildren(sFrag);
    } else {
      strip.classList.add("hidden");
      strip.replaceChildren();
    }
  }

  // Pre-compute how many reading types each reciterKey has across the catalog
  const keyCounts = new Map();
  for (const r of all) {
    keyCounts.set(r.reciterKey, (keyCounts.get(r.reciterKey) || 0) + 1);
  }

  const filtered = all.filter((r) => {
    if (reciterFullOnly && (!Array.isArray(r.surahs) || r.surahs.length < 114)) return false;
    if (reciterEra !== "all" && r.era !== reciterEra) return false;
    if (reciterRiwaya !== "all" && r.riwaya !== reciterRiwaya) return false;
    if (reciterFilter === "word_sync" && !r.quranComId) return false;
    if (reciterFilter === "sync" && !r.timingId && !r.quranComId) return false;
    if (reciterFilter === "murattal" && r.readingType !== "murattal") return false;
    if (reciterFilter === "mujawwad" && r.readingType !== "mujawwad") return false;
    if (reciterFilter === "muallim" && r.readingType !== "muallim") return false;
    if (reciterFilter === "taraweeh" && r.readingType !== "taraweeh") return false;
    if (reciterFilter === "special" && r.readingType !== "special") return false;
    if (reciterFilter === "fav" && !state.favorite_reciters.includes(r.id)) return false;

    if (!q) return true;
    return normalizeArabic(
      `${r.name} ${r.style} ${r.readingTypeLabel || ""} ${r.riwaya || ""} ${r.eraLabel || ""}`
    ).includes(q);
  });

  els["reciter-modal-title"].textContent = `القراء وأنواع القراءات (${toArabicDigits(filtered.length)})`;

  if (filtered.length === 0) {
    els["reciter-list"].innerHTML = `
      <div class="empty-state empty-state--rich">
        <span>لا توجد تلاوات مطابقة لهذا التصفية حاليًا</span>
        <button id="reset-reciter-filters-btn" class="glass-pill active" type="button">إظهار كل القراء</button>
      </div>
    `;
    document.getElementById("reset-reciter-filters-btn")?.addEventListener("click", () => {
      reciterSearchQuery = "";
      reciterFilter = "all";
      reciterRiwaya = "all";
      reciterEra = "all";
      els["reciter-search"].value = "";
      els["riwaya-filter"].value = "all";
      els["reciter-filters"].querySelectorAll("[data-filter]").forEach((b) => {
        b.classList.toggle("active", b.dataset.filter === "all");
      });
      els["era-filters"].querySelectorAll("[data-era]").forEach((b) => {
        b.classList.toggle("active", b.dataset.era === "all");
      });
      renderRecitersModal();
    });
    return;
  }

  const fragment = document.createDocumentFragment();
  for (const reciter of filtered.slice(0, 160)) {
    const isFavRec = state.favorite_reciters.includes(reciter.id);
    const variantCount = keyCounts.get(reciter.reciterKey) || 1;
    const prof = getReciterProfile(reciter);
    const card = document.createElement("div");
    card.className = `reciter-card${reciter.id === state.last_reciter_id ? " active" : ""}`;
    card.setAttribute("role", "button");
    card.tabIndex = 0;

    card.innerHTML = `
      <div class="reciter-card-head">
        <div class="reciter-card-person">
          <img class="reciter-avatar reciter-avatar--card" src="${prof.avatarUrl}" alt="${reciter.name}" loading="lazy" decoding="async" />
          <div style="min-width:0">
            <div class="reciter-name">${reciter.name}</div>
            <div class="reciter-style">${reciter.style}</div>
          </div>
        </div>
        <button class="reciter-fav-btn${isFavRec ? " active" : ""}" type="button" data-tooltip="تفضيل القارئ">♥</button>
      </div>
      <div class="reciter-card-badges">
        <span class="mini-tag mini-tag--style">${reciter.readingTypeLabel || "المصحف المرتل"}</span>
        ${reciter.riwaya ? `<span class="mini-tag mini-tag--riwaya">${reciter.riwaya}</span>` : ""}
        ${reciter.eraLabel ? `<span class="mini-tag mini-tag--era">${reciter.eraLabel}</span>` : ""}
        ${variantCount > 1 ? `<span class="mini-tag mini-tag--multi">${toArabicDigits(variantCount)} قراءات</span>` : ""}
        ${reciter.quranComId ? '<span class="mini-tag mini-tag--sync">كلمة بكلمة</span>' : reciter.timingId ? '<span class="mini-tag mini-tag--sync">تتبع الآيات</span>' : ""}
        <span class="mini-tag">${toArabicDigits(reciter.surahs?.length || 114)} سورة</span>
      </div>
    `;
    const avatarImg = card.querySelector("img");
    avatarImg?.addEventListener("error", () => {
      avatarImg.src = prof.fallbackAvatar;
    });

    card.querySelector(".reciter-fav-btn").addEventListener("click", (e) => {
      e.stopPropagation();
      toggleFavoriteReciter(reciter.id);
      renderRecitersModal();
    });
    card.addEventListener("click", async () => {
      await selectReciter(reciter.id);
      closeRecitersModal();
    });
    fragment.appendChild(card);
  }

  els["reciter-list"].replaceChildren(fragment);
}

function renderPlaylistModal() {
  const state = getState();
  const curSurah = state.last_surah;
  const fragment = document.createDocumentFragment();

  for (const pl of state.playlists) {
    const included = pl.surahs.includes(curSurah);
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `reciter-option${included ? " active" : ""}`;
    btn.innerHTML = `
      <span>
        <div class="reciter-name">${pl.name}</div>
        <div class="reciter-style">${toArabicDigits(pl.surahs.length)} سور</div>
      </span>
      <span class="download-badge">${included ? "مضافة ✓" : "+ إضافة"}</span>
    `;
    btn.addEventListener("click", () => {
      const added = toggleSurahInPlaylist(pl.id, curSurah);
      renderPlaylistModal();
      renderSidebar();
      showToast(added ? `أُضيفت إلى ${pl.name}` : `أُزيلت من ${pl.name}`);
    });
    fragment.appendChild(btn);
  }

  els["playlist-modal-list"].replaceChildren(fragment);
}

async function renderSettingsModal() {
  const state = getState();
  const mediaMode = state.auto_rotate_media || "all";

  if (els["bg-media-filters"]) {
    els["bg-media-filters"].querySelectorAll("[data-bg-media]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.bgMedia === mediaMode);
    });
  }

  if (els["theme-swatches-grid"]) {
    const activeTheme = state.ui_theme || "liquid_glass";
    const tFrag = document.createDocumentFragment();
    for (const th of UI_THEMES) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `theme-swatch-btn${activeTheme === th.id ? " active" : ""}`;
      btn.dataset.themeId = th.id;
      btn.innerHTML = `<span class="theme-swatch-dot" style="background:${th.swatch}"></span><span>${th.label}</span>`;
      btn.addEventListener("click", () => {
        updateState({ ui_theme: th.id }, true);
        applyUiTheme(th.id);
        renderSettingsModal();
        showToast(`تم تفعيل المظهر: ${th.label}`);
      });
      tFrag.appendChild(btn);
    }
    els["theme-swatches-grid"].replaceChildren(tFrag);
  }

  if (els["bg-category-filters"]) {
    const catFrag = document.createDocumentFragment();
    for (const cat of BACKGROUND_CATEGORIES) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.dataset.bgCat = cat.id;
      btn.className = `glass-pill${bgCategoryFilter === cat.id ? " active" : ""}`;
      btn.textContent = cat.label;
      btn.addEventListener("click", () => {
        bgCategoryFilter = cat.id;
        renderSettingsModal();
      });
      catFrag.appendChild(btn);
    }
    els["bg-category-filters"].replaceChildren(catFrag);
  }

  const fragment = document.createDocumentFragment();
  const list = getBackgroundsByCategory(bgCategoryFilter, mediaMode);

  for (const bg of list) {
    const card = document.createElement("button");
    card.type = "button";
    card.className = `bg-card${state.background_id === bg.id ? " active" : ""}`;
    const thumbSrc = bg.thumb || bg.src;
    card.innerHTML = `
      <img src="${thumbSrc}" alt="${bg.label}" loading="lazy" />
      ${bg.badge ? `<span class="bg-card-badge">${bg.badge}</span>` : ""}
      <span class="bg-card-label">${bg.label}</span>
    `;
    card.addEventListener("click", async () => {
      updateState({ background_id: bg.id }, true);
      await applyBackground(bg.id, state.custom_background_path);
      renderSettingsModal();
      showToast(`تم تفعيل خلفية: ${bg.label}`);
    });
    fragment.appendChild(card);
  }

  if (state.custom_background_path) {
    const isVid = /\.(mp4|webm)(\?.*)?$/i.test(state.custom_background_path);
    let customUrl = isVid ? "" : resolveBackgroundUrl("custom", state.custom_background_path);
    if (!isVid && (customUrl.startsWith("asset") || customUrl.includes("asset.localhost")) && invoke) {
      const dataUrl = await invoke("read_custom_background_data_url").catch(() => null);
      if (dataUrl) customUrl = dataUrl;
    }
    const customCard = document.createElement("button");
    customCard.type = "button";
    customCard.className = `bg-card${state.background_id === "custom" ? " active" : ""}`;
    const previewImg = isVid
      ? (BUILTIN_BACKGROUNDS.find((b) => b.kind === "video")?.thumb || BUILTIN_BACKGROUNDS[0].thumb || BUILTIN_BACKGROUNDS[0].src)
      : customUrl;
    customCard.innerHTML = `
      <img src="${previewImg}" alt="خلفية مخصصة" />
      ${isVid ? `<span class="bg-card-badge">فيديو حي</span>` : ""}
      <span class="bg-card-label">${isVid ? "فيديو مخصص 4K" : "صورتك المخصصة"}</span>
    `;
    customCard.addEventListener("click", async () => {
      updateState({ background_id: "custom" }, true);
      await applyBackground("custom", state.custom_background_path);
      renderSettingsModal();
      showToast("تم تفعيل صورتك المخصصة");
    });
    fragment.appendChild(customCard);
  }

  els["bg-grid"].replaceChildren(fragment);

  const autoSwitch = els["setting-auto-rotate-toggle"];
  if (autoSwitch) {
    const isAuto = Boolean(state.auto_rotate_bg);
    autoSwitch.classList.toggle("active", isAuto);
    autoSwitch.setAttribute("aria-checked", isAuto ? "true" : "false");
  }
  if (els["setting-auto-rotate-interval"]) {
    els["setting-auto-rotate-interval"].value = String(state.auto_rotate_secs || 120);
  }

  const glassPct = Math.round((state.glass_intensity ?? 0.55) * 100);
  const bgPct = Math.round((state.bg_brightness ?? 0.92) * 100);
  const fontPct = Math.round((state.font_scale ?? 1.0) * 100);
  if (els["setting-glass-slider"]) {
    els["setting-glass-slider"].value = String(state.glass_intensity ?? 0.55);
    els["setting-glass-val"].textContent = `${glassPct}%`;
    syncSliderFill(els["setting-glass-slider"]);
  }
  if (els["setting-bg-slider"]) {
    els["setting-bg-slider"].value = String(state.bg_brightness ?? 0.92);
    els["setting-bg-val"].textContent = `${bgPct}%`;
    syncSliderFill(els["setting-bg-slider"]);
  }
  if (els["setting-font-slider"]) {
    els["setting-font-slider"].value = String(state.font_scale ?? 1.0);
    els["setting-font-val"].textContent = `${fontPct}%`;
    syncSliderFill(els["setting-font-slider"]);
  }
  updateSubtitleSwitchUI(Boolean(state.show_subtitle_ayah));
  applySyncOffsetMs(state.sync_offset_ms ?? 75, false);
  applyOptionalFeatureToggles(state);

  if (els["setting-download-dir-text"] && player) {
    player.getDownloadDirectory().then((info) => {
      if (info?.path && els["setting-download-dir-text"]) {
        els["setting-download-dir-text"].textContent = info.path;
      }
    }).catch(() => {});
  }
  if (els["setting-tafsir-status"] && invoke) {
    invoke("count_cached_tafsir").then((n) => {
      if (els["setting-tafsir-status"]) {
        els["setting-tafsir-status"].textContent = `محفوظ منه ${toArabicDigits(Number(n) || 0)} من ١١٤ سورة`;
      }
    }).catch(() => {});
  }
  if (els["setting-autostart-toggle"] && invoke) {
    invoke("get_windows_autostart").then((enabled) => {
      const sw = els["setting-autostart-toggle"];
      if (!sw) return;
      sw.classList.toggle("active", Boolean(enabled));
      sw.setAttribute("aria-checked", enabled ? "true" : "false");
    }).catch(() => {});
  }
}

function renderKhatmaPanel() {
  const state = getState();
  const plan = state.khatma;
  if (!plan) {
    els["khatma-progress-meta"].textContent = "لم تبدأ خطة ختمة بعد — اختر المدة المناسبة للبدء";
    els["khatma-content"].innerHTML = `
      <div class="hifz-stage-box empty-state--rich">
        <div class="mix-title">ابدأ وردك اليومي للختمة</div>
        <div class="surah-sub">اختر المدة المناسبة ليقوم التطبيق بتقسيم سور المصحف الشريف الـ ١١٤ إلى أوراد يومية متوازنة</div>
        <div class="home-hero-actions">
          <button class="glass-pill quick-khatma-btn" data-days="7" type="button">ختمة ٧ أيام</button>
          <button class="glass-pill quick-khatma-btn" data-days="15" type="button">ختمة ١٥ يوم</button>
          <button class="glass-pill active quick-khatma-btn" data-days="30" type="button">ختمة ٣٠ يوم (الموصى بها)</button>
          <button class="glass-pill quick-khatma-btn" data-days="60" type="button">ختمة ٦٠ يوم</button>
        </div>
      </div>
    `;
    els["khatma-content"].querySelectorAll(".quick-khatma-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        const days = Number(btn.dataset.days) || 30;
        if (els["khatma-days-select"]) els["khatma-days-select"].value = String(days);
        updateState({ khatma: { days, start_day: todayEpochDay(), done_days: [] } }, true);
        renderKhatmaPanel();
      });
    });
    return;
  }

  const schedule = buildKhatmaSchedule(surahs, plan.days);
  const doneSet = new Set(plan.done_days || []);
  const startDay = Number(plan.start_day) || todayEpochDay();
  const elapsedDays = Math.min(plan.days - 1, Math.max(0, todayEpochDay() - startDay));
  const behindCount = Math.max(0, elapsedDays + 1 - doneSet.size);
  const behindLabel =
    doneSet.size >= plan.days
      ? " • أتممت الختمة بحمد الله!"
      : behindCount > 0
        ? ` • متبقي عليك ${toArabicDigits(behindCount)} ورد حتى اليوم`
        : " • منتظم مع الجدول اليومي ✓";
  els["khatma-progress-meta"].textContent = `أتممت ${toArabicDigits(doneSet.size)} من ${toArabicDigits(plan.days)} وردًا${behindLabel}`;

  const fragment = document.createDocumentFragment();
  for (const wird of schedule) {
    const isDone = doneSet.has(wird.dayIndex);
    const isToday = wird.dayIndex === elapsedDays && !isDone;
    const card = document.createElement("div");
    card.className = `wird-card${isDone ? " is-done" : isToday ? " active" : ""}`;
    card.innerHTML = `
      <div class="topbar-group">
        <strong>اليوم ${toArabicDigits(wird.dayIndex + 1)}${isToday ? " (ورد اليوم)" : ""}</strong>
      </div>
      <div class="surah-sub">${formatWirdSummary(wird)}</div>
      <div class="topbar-group">
        <button class="glass-pill open-wird-btn" type="button">اقرأ</button>
        <button class="glass-pill toggle-wird-btn" type="button">${isDone ? "مكتمل ✓" : "تحديد كمكتمل"}</button>
      </div>
    `;
    card.querySelector(".open-wird-btn").addEventListener("click", () => {
      browseSurahInReader(wird.startSurah);
      switchWorkspaceMode("reader");
    });
    card.querySelector(".toggle-wird-btn").addEventListener("click", () => {
      const nextDone = isDone
        ? (plan.done_days || []).filter((d) => d !== wird.dayIndex)
        : [...(plan.done_days || []), wird.dayIndex];
      updateState({ khatma: { ...plan, done_days: nextDone } }, true);
      renderKhatmaPanel();
    });
    fragment.appendChild(card);
  }
  els["khatma-content"].replaceChildren(fragment);
}

function getMemorizedTotal(memObj = {}) {
  let total = 0;
  for (const ranges of Object.values(memObj || {})) {
    if (!Array.isArray(ranges)) continue;
    for (const pair of ranges) {
      if (!Array.isArray(pair) || pair.length < 2) continue;
      total += Math.max(0, Number(pair[1]) - Number(pair[0]) + 1);
    }
  }
  return total;
}

function addMemorizedRange(surahNum, a0, a1) {
  const state = getState();
  const mem = { ...(state.hifz_memorized || {}) };
  const review = { ...(state.hifz_review || {}) };
  const list = [...(mem[surahNum] || []), [Math.min(a0, a1), Math.max(a0, a1)]].sort((x, y) => x[0] - y[0]);
  const merged = [];
  for (const r of list) {
    const last = merged[merged.length - 1];
    if (last && r[0] <= last[1] + 1) {
      last[1] = Math.max(last[1], r[1]);
    } else {
      merged.push([...r]);
    }
  }
  mem[surahNum] = merged;
  review[surahNum] = Date.now();
  updateState({ hifz_memorized: mem, hifz_review: review }, true);
}

function renderHifzPanel() {
  if (els["hifz-surah-select"].options.length === 0) {
    for (const s of surahs) {
      const opt = document.createElement("option");
      opt.value = String(s.n);
      opt.textContent = `${toArabicDigits(s.n)}. ${s.name}`;
      els["hifz-surah-select"].appendChild(opt);
    }
    els["hifz-surah-select"].value = String(getState().last_surah);
  }
  if (els["hifz-mastery-bar"]) {
    const state = getState();
    const totalMem = getMemorizedTotal(state.hifz_memorized);
    const revEntries = Object.entries(state.hifz_review || {});
    const sevenDaysMs = 7 * 86400000;
    const dueCount = revEntries.filter(([, ts]) => Date.now() - Number(ts) > sevenDaysMs).length;
    els["hifz-mastery-bar"].innerHTML = `
      <div>
        <strong>سجل الحفظ التراكمي: ${toArabicDigits(totalMem)} / ٦٢٣٦ آية</strong>
        <div class="brand-subtitle">${dueCount > 0 ? `${toArabicDigits(dueCount)} سور تحتاج مراجعة (مرّ أكثر من ٧ أيام)` : "حفظك منتظم — واصل المراجعة اليومية"}</div>
      </div>
      <span class="mini-tag mini-tag--sync">${Math.min(100, Math.round((totalMem / 6236) * 100))}% من المصحف</span>
    `;
  }
}

async function selectSurah(surahNumber, autoplay = true) {
  if (autoplay && radio?.active) {
    radio.stop();
  }
  const clamped = Math.max(1, Math.min(114, surahNumber));
  const reciter = getReciterById(getState().last_reciter_id);
  if (Array.isArray(reciter.surahs) && reciter.surahs.length > 0 && !reciter.surahs.includes(clamped)) {
    showToast(`هذا التسجيل (${reciter.eraLabel || reciter.style}) لا يتضمن ${getSurahByNumber(clamped)?.name || ""}`);
  }
  readerSurah = clamped;
  updateState({ last_surah: clamped, last_position_secs: 0 }, true);
  resetSyncHighlightState();

  els["ayah-subtitle-bar"].classList.add("hidden");
  renderSidebar();
  renderReader();
  renderPlayerMetadata();

  await player.loadTrack(reciter, clamped, autoplay, 0);
}

let pendingTrackLoadTimer = null;

async function selectReciter(reciterId, keepPlayingOrForce = null) {
  if (radio?.active) {
    radio.stop();
  }
  const reciter = getReciterById(reciterId);
  const wasPlaying = keepPlayingOrForce !== null ? Boolean(keepPlayingOrForce) : !player.audio.paused;
  let targetSurah = getState().last_surah;
  if (Array.isArray(reciter.surahs) && reciter.surahs.length > 0 && !reciter.surahs.includes(targetSurah)) {
    targetSurah = reciter.surahs[0];
    showToast(`هذه الحقبة تبدأ بسورة ${getSurahByNumber(targetSurah)?.name || targetSurah}`);
  }
  readerSurah = targetSurah;
  updateState({ last_reciter_id: reciter.id, last_surah: targetSurah, last_position_secs: 0 }, false);
  resetSyncHighlightState();

  // Render Coverflow & header synchronously on frame 0 before any async QA surah lookup
  renderPlayerMetadata();
  if (!els["reader-panel"]?.classList.contains("hidden")) {
    renderReader();
  }
  if (els["app-shell"]?.classList.contains("drawer-open")) {
    renderSidebar();
  }
  if (!els["reciter-modal"]?.classList.contains("hidden")) {
    renderRecitersModal();
  }
  showToast(`القارئ: ${reciter.name} — ${getVariantShortLabel(reciter)}`);

  if (reciter.qaQariId) {
    await resolveQaSurahsForReciter(reciter);
  }

  clearTimeout(pendingTrackLoadTimer);
  pendingTrackLoadTimer = setTimeout(() => {
    player.loadTrack(reciter, targetSurah, wasPlaying, 0);
  }, 110);
}

function applyFontScale(scale) {
  const clamped = Math.max(0.75, Math.min(1.65, Number(scale.toFixed(2))));
  document.documentElement.style.setProperty("--quran-font-scale", String(clamped));
  updateState({ font_scale: clamped }, true);
  if (els["setting-font-slider"]) {
    els["setting-font-slider"].value = String(clamped);
    els["setting-font-val"].textContent = `${Math.round(clamped * 100)}%`;
  }
}

function setActiveSidebarTab(tab) {
  activeTab = tab;
  els["tab-all-surahs"].classList.toggle("active", tab === "all");
  els["tab-favorites"].classList.toggle("active", tab === "favorites");
  els["tab-playlists"].classList.toggle("active", tab === "playlists");
  renderSidebar();
}

function bindUIEvents() {
  els["toggle-sidebar-btn"].addEventListener("click", () => {
    setZenMode(false);
    const open = els["app-shell"].classList.toggle("drawer-open");
    els["toggle-sidebar-btn"].classList.toggle("active", open);
    if (open) renderSidebar();
  });

  document.querySelector(".main-workspace")?.addEventListener("click", (e) => {
    if (e.target?.closest?.("#reader-index-toggle-btn")) return;
    if (els["app-shell"].classList.contains("drawer-open")) {
      els["app-shell"].classList.remove("drawer-open");
      els["toggle-sidebar-btn"].classList.remove("active");
    }
  });

  els["zen-mode-btn"].addEventListener("click", () => {
    setZenMode(!els["app-shell"].classList.contains("zen-mode"));
  });

  els["mode-home-btn"]?.addEventListener("click", () => switchWorkspaceMode("home"));
  els["mode-reader-btn"].addEventListener("click", () => switchWorkspaceMode("reader"));
  els["mode-mushaf3d-btn"]?.addEventListener("click", () => switchWorkspaceMode("mushaf3d"));
  els["mode-tv-now-btn"]?.addEventListener("click", () => switchWorkspaceMode("tv-now"));
  els["mode-khatma-btn"].addEventListener("click", () => switchWorkspaceMode("khatma"));
  els["mode-hifz-btn"].addEventListener("click", () => switchWorkspaceMode("hifz"));
  els["mode-prayer-btn"]?.addEventListener("click", () => switchWorkspaceMode("prayer"));
  els["prayer-next-pill"]?.addEventListener("click", () => switchWorkspaceMode("prayer"));
  els["reader-index-toggle-btn"]?.addEventListener("click", (e) => {
    e.stopPropagation();
    els["toggle-sidebar-btn"]?.click();
  });

  // Phone Top Bar, Home Cards, Mini-Player, Now Playing Sheet & More Sheet
  els["phone-search-btn"]?.addEventListener("click", () => els["toggle-sidebar-btn"]?.click());
  els["phone-reciters-btn"]?.addEventListener("click", () => els["open-reciters-btn"]?.click());
  els["phone-settings-btn"]?.addEventListener("click", () => els["open-settings-btn"]?.click());
  els["phone-continue-card"]?.addEventListener("click", () => {
    if (player?.audio?.paused) selectSurah(getState().last_surah, true);
    switchWorkspaceMode("reader");
  });
  els["phone-radio-card"]?.addEventListener("click", () => els["radio-toggle-btn"]?.click());
  els["phone-mini-open-btn"]?.addEventListener("click", () => openPhoneNowPlaying());
  els["phone-mini-play-btn"]?.addEventListener("click", () => els["play-pause-btn"]?.click());
  els["phone-mini-next-btn"]?.addEventListener("click", () => els["next-surah-btn"]?.click());
  els["phone-np-close-btn"]?.addEventListener("click", () => closePhoneNowPlaying());
  els["phone-now-playing-sheet"]?.addEventListener("click", (e) => {
    if (e.target === els["phone-now-playing-sheet"]) closePhoneNowPlaying();
  });
  els["phone-np-reciter-btn"]?.addEventListener("click", () => {
    closePhoneNowPlaying();
    els["open-reciters-btn"]?.click();
  });
  els["phone-np-fav-btn"]?.addEventListener("click", () => els["reader-fav-btn"]?.click());
  els["phone-np-repeat"]?.addEventListener("click", () => els["repeat-btn"]?.click());
  els["phone-np-prev"]?.addEventListener("click", () => els["prev-surah-btn"]?.click());
  els["phone-np-back10"]?.addEventListener("click", () => els["seek-back-btn"]?.click());
  els["phone-np-play"]?.addEventListener("click", () => els["play-pause-btn"]?.click());
  els["phone-np-fwd10"]?.addEventListener("click", () => els["seek-fwd-btn"]?.click());
  els["phone-np-next"]?.addEventListener("click", () => els["next-surah-btn"]?.click());
  els["phone-np-seek"]?.addEventListener("input", () => { if (player) player.isSeeking = true; });
  els["phone-np-seek"]?.addEventListener("change", (e) => {
    if (!player) return;
    player.seekToPercent(Number(e.target.value));
    player.isSeeking = false;
  });
  els["phone-act-sleep"]?.addEventListener("click", () => {
    closePhoneNowPlaying();
    openDockPopover("sleep");
  });
  els["phone-act-ambient"]?.addEventListener("click", () => {
    closePhoneNowPlaying();
    openDockPopover("ambient");
  });
  els["phone-act-speed"]?.addEventListener("click", () => {
    els["speed-btn"]?.click();
    updatePhonePlayerSync();
  });
  els["phone-act-sync"]?.addEventListener("click", async () => {
    closePhoneNowPlaying();
    await renderSettingsModal();
    els["settings-modal"]?.classList.remove("hidden");
    setTimeout(() => {
      els["setting-sync-offset-slider"]?.scrollIntoView({ behavior: "smooth", block: "center" });
    }, 80);
  });
  els["phone-act-radio"]?.addEventListener("click", () => els["radio-toggle-btn"]?.click());
  els["phone-act-download"]?.addEventListener("click", () => {
    if (!window.__TAURI__) {
      const st = getState();
      const rec = getReciterById(st.last_reciter_id);
      const surahUrl = player?.currentUrl || rec?.surahUrls?.[st.last_surah] || "";
      if (surahUrl && surahUrl.startsWith("https://")) {
        const a = document.createElement("a");
        a.href = surahUrl;
        a.target = "_blank";
        a.rel = "noopener noreferrer";
        a.click();
        showToast("جاري بدء تحميل السورة...");
      } else {
        showToast("ابدأ تشغيل السورة أولًا لتحميلها");
      }
      return;
    }
    closePhoneNowPlaying();
    openDockPopover("download");
  });
  els["phone-act-tafsir"]?.addEventListener("click", () => {
    closePhoneNowPlaying();
    const s = getSurahByNumber(getState().last_surah);
    const a = s?.ayahs?.find((x) => x.n === (lastActiveAyah || 1)) || s?.ayahs?.[0];
    if (s && a) openTafsirForAyah(s.n, a);
  });
  els["phone-act-zen"]?.addEventListener("click", () => {
    closePhoneNowPlaying();
    setZenMode(true);
  });

  els["close-phone-more-btn"]?.addEventListener("click", () => closePhoneMoreSheet());
  els["phone-more-sheet"]?.addEventListener("click", (e) => {
    if (e.target === els["phone-more-sheet"]) closePhoneMoreSheet();
  });
  document.querySelectorAll("[data-more-action]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const act = btn.dataset.moreAction;
      closePhoneMoreSheet();
      if (act === "khatma" || act === "hifz" || act === "prayer") {
        switchWorkspaceMode(act);
      } else if (act === "downloads") {
        openDockPopover("download");
      } else if (act === "settings") {
        els["open-settings-btn"]?.click();
      } else if (act === "help") {
        openHelpModal("about");
      }
    });
  });

  // Android TV Hero & Big-Screen Now Playing Stage
  els["tv-hero-play-btn"]?.addEventListener("click", () => {
    if (radio?.active) {
      radio.stop();
      renderPlayerMetadata();
    } else if (player?.audio?.paused) {
      player.togglePlayPause();
    }
    switchWorkspaceMode("tv-now");
  });
  els["tv-hero-stage-btn"]?.addEventListener("click", () => switchWorkspaceMode("tv-now"));
  els["tv-hero-radio-btn"]?.addEventListener("click", () => {
    els["radio-toggle-btn"]?.click();
    switchWorkspaceMode("tv-now");
  });
  els["tv-hero-all-reciters-btn"]?.addEventListener("click", () => els["open-reciters-btn"]?.click());

  els["tv-np-prev-btn"]?.addEventListener("click", () => els["prev-surah-btn"]?.click());
  els["tv-np-back10-btn"]?.addEventListener("click", () => els["seek-back-btn"]?.click());
  els["tv-np-play-btn"]?.addEventListener("click", () => els["play-pause-btn"]?.click());
  els["tv-np-fwd10-btn"]?.addEventListener("click", () => els["seek-fwd-btn"]?.click());
  els["tv-np-next-btn"]?.addEventListener("click", () => els["next-surah-btn"]?.click());
  els["tv-np-repeat-btn"]?.addEventListener("click", () => {
    els["repeat-btn"]?.click();
    renderTvNowPlaying();
  });
  els["tv-np-speed-btn"]?.addEventListener("click", () => {
    els["speed-btn"]?.click();
    renderTvNowPlaying();
  });
  els["tv-np-sync-dec"]?.addEventListener("click", () => {
    const clean = applySyncOffsetMs((getState().sync_offset_ms ?? 75) - 100, true);
    renderTvNowPlaying();
    showToast(`توقيت التزامن: ${formatSyncOffsetLabel(clean)}`);
  });
  els["tv-np-sync-inc"]?.addEventListener("click", () => {
    const clean = applySyncOffsetMs((getState().sync_offset_ms ?? 75) + 100, true);
    renderTvNowPlaying();
    showToast(`توقيت التزامن: ${formatSyncOffsetLabel(clean)}`);
  });
  const stepTvVolume = (delta) => {
    const nextVol = Math.max(0, Math.min(1, Number(((getState().volume ?? 0.85) + delta).toFixed(2))));
    player?.setVolume(nextVol);
    radio?.setVolume(nextVol);
    if (els["volume-slider"]) {
      els["volume-slider"].value = String(nextVol);
      syncSliderFill(els["volume-slider"]);
    }
    updateState({ volume: nextVol }, true);
    renderTvNowPlaying();
  };
  els["tv-np-vol-dec"]?.addEventListener("click", () => stepTvVolume(-0.1));
  els["tv-np-vol-inc"]?.addEventListener("click", () => stepTvVolume(0.1));
  els["tv-np-sleep-btn"]?.addEventListener("click", () => openDockPopover("sleep"));
  els["tv-np-radio-btn"]?.addEventListener("click", () => {
    els["radio-toggle-btn"]?.click();
    renderTvNowPlaying();
  });
  els["tv-np-zen-btn"]?.addEventListener("click", () => setZenMode(true));
  els["prayer-city-select"]?.addEventListener("change", (e) => {
    updateState({ prayer_city: e.target.value }, true);
    selectedPrayerIndex = null;
    updateTopbarPrayerPill();
    renderPrayerWheelPanel();
  });

  // Focused hover-only mouse-wheel controls with cooldown so one flick changes only the hovered item
  bindWheelStep(els["reciter-bio-carousel"], (dir) => stepBioCarousel(dir), 220, 32);
  bindWheelStep(els["player-surah-btn"], (dir) => stepSurahByWheel(dir), 220, 32);
  bindWheelStep(els["surah-art-badge"], (dir) => stepSurahByWheel(dir), 220, 32);
  bindWheelStep(els["player-reciter-name"], (dir) => stepBioCarousel(dir), 220, 32);
  bindWheelStep(document.getElementById("topbar-reciter-btn"), (dir) => stepBioCarousel(dir), 220, 32);
  bindWheelStep(els["reciter-style-trigger-btn"], (dir) => stepVariantByWheel(dir), 220, 32);
  bindWheelStep(els["seek-slider"], (dir) => {
    if (!radio?.active) player?.seekBy(dir * 10);
  }, 150, 24);
  bindWheelStep(els["volume-slider"], (dir) => {
    const step = dir < 0 ? 0.05 : -0.05;
    const nextVol = Math.max(0, Math.min(1, Number(((getState().volume ?? 0.85) + step).toFixed(2))));
    player?.setVolume(nextVol);
    radio?.setVolume(nextVol);
    if (els["volume-slider"]) {
      els["volume-slider"].value = String(nextVol);
      syncSliderFill(els["volume-slider"]);
    }
    updateState({ volume: nextVol });
  }, 60, 16);
  bindWheelStep(els["prayer-wheel-ring"], (dir) => {
    const items = computePrayerTimesForCity(getState().prayer_city || "cairo")?.items || [];
    if (!items.length) return;
    selectedPrayerIndex = ((selectedPrayerIndex ?? 0) + dir + items.length) % items.length;
    renderPrayerWheelPanel();
  }, 190, 28);

  document.querySelectorAll("[data-pin-surah]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const s = Number(btn.dataset.pinSurah) || 1;
      browseSurahInReader(s);
      switchWorkspaceMode("reader");
    });
  });

  els["bio-prev-btn"]?.addEventListener("click", () => stepBioCarousel(-1));
  els["bio-next-btn"]?.addEventListener("click", () => stepBioCarousel(1));
  els["friday-listen-btn"]?.addEventListener("click", () => selectSurah(18, true));
  els["friday-read-btn"]?.addEventListener("click", () => {
    browseSurahInReader(18);
    switchWorkspaceMode("reader");
  });

  els["player-surah-btn"]?.addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("surahs");
  });
  els["surah-art-badge"]?.addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("surahs");
  });
  els["dock-surah-search"]?.addEventListener("input", (e) => {
    dockSurahQuery = e.target.value;
    renderDockSurahPicker();
  });

  els["ambient-popover-btn"]?.addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("ambient");
  });
  els["ambient-stop-all-btn"]?.addEventListener("click", () => {
    for (const t of AMBIENT_TRACKS) ambient.setLevel(t.id, 0);
    renderAmbientPopover();
    showToast("تم إيقاف كل أصوات الطبيعة");
  });

  els["reciter-style-trigger-btn"]?.addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("styles");
  });
  document.addEventListener("click", (e) => {
    if (
      activeDockPopover &&
      !e.target.closest(".dock-popover") &&
      !e.target.closest("#reciter-style-trigger-btn") &&
      !e.target.closest("#player-surah-btn") &&
      !e.target.closest("#surah-art-badge") &&
      !e.target.closest("#ambient-popover-btn") &&
      !e.target.closest("#sleep-timer-btn")
    ) {
      closeAllDockPopovers();
    }
  });

  els["tab-all-surahs"].addEventListener("click", () => setActiveSidebarTab("all"));
  els["tab-favorites"].addEventListener("click", () => setActiveSidebarTab("favorites"));
  els["tab-playlists"].addEventListener("click", () => setActiveSidebarTab("playlists"));

  els["surah-search"].addEventListener("input", (e) => {
    searchQuery = e.target.value;
    renderSidebar();
  });

  els["add-to-playlist-btn"].addEventListener("click", () => {
    renderPlaylistModal();
    els["playlist-modal"].classList.remove("hidden");
  });
  els["close-playlist-btn"].addEventListener("click", () => els["playlist-modal"].classList.add("hidden"));
  els["playlist-modal"].addEventListener("click", (e) => {
    if (e.target === els["playlist-modal"]) els["playlist-modal"].classList.add("hidden");
  });
  els["create-playlist-btn"].addEventListener("click", () => {
    const created = createPlaylist(els["new-playlist-input"].value);
    if (created) {
      els["new-playlist-input"].value = "";
      toggleSurahInPlaylist(created.id, getState().last_surah);
      renderPlaylistModal();
      renderSidebar();
      showToast(`تم إنشاء ${created.name} وإضافة السورة`);
    }
  });

  els["toggle-view-mode-btn"].addEventListener("click", () => {
    verseMode = !verseMode;
    renderReader();
  });

  els["font-inc-btn"].addEventListener("click", () => applyFontScale(getState().font_scale + 0.1));
  els["font-dec-btn"].addEventListener("click", () => applyFontScale(getState().font_scale - 0.1));

  els["reader-fav-btn"].addEventListener("click", () => {
    const added = toggleFavoriteSurah(readerSurah);
    renderReader();
    renderSidebar();
    showToast(added ? "أُضيفت السورة إلى المفضلة" : "أُزيلت السورة من المفضلة");
  });

  els["reader-prev-btn"].addEventListener("click", () => {
    if (readerSurah > 1) browseSurahInReader(readerSurah - 1);
  });
  els["reader-next-btn"].addEventListener("click", () => {
    if (readerSurah < 114) browseSurahInReader(readerSurah + 1);
  });
  els["reader-scroll"]?.addEventListener(
    "scroll",
    () => updateReaderReturnButton(),
    { passive: true }
  );
  els["reader-return-btn"]?.addEventListener("click", () => {
    const playingSurah = getState().last_surah;
    if (readerSurah !== playingSurah) {
      browseSurahInReader(playingSurah);
    }
    const targetNum = lastActiveAyah || 1;
    const entry = ayahElementsMap.get(targetNum);
    entry?.unit.scrollIntoView({ behavior: "smooth", block: "center" });
    setTimeout(updateReaderReturnButton, 260);
  });

  els["play-pause-btn"].addEventListener("click", () => {
    if (radio?.active) {
      radio.stop();
      renderPlayerMetadata();
      showToast("تم إيقاف إذاعة القرآن الكريم");
      return;
    }
    player.togglePlayPause();
  });

  els["radio-toggle-btn"].addEventListener("click", () => {
    if (radio.active) {
      radio.stop();
      renderPlayerMetadata();
      showToast("تم إيقاف إذاعة القرآن الكريم — القاهرة");
    } else {
      if (hifz?.active) hifz.stop();
      player.audio.pause();
      radio.start();
      renderPlayerMetadata();
      showToast("جاري تشغيل إذاعة القرآن الكريم من القاهرة");
    }
  });
  els["seek-back-btn"].addEventListener("click", () => player.seekBy(-10));
  els["seek-fwd-btn"].addEventListener("click", () => player.seekBy(10));
  els["prev-surah-btn"].addEventListener("click", () => {
    const cur = getState().last_surah;
    selectSurah(cur > 1 ? cur - 1 : 114, true);
  });
  els["next-surah-btn"].addEventListener("click", () => {
    const cur = getState().last_surah;
    selectSurah(cur < 114 ? cur + 1 : 1, true);
  });

  els["speed-btn"].addEventListener("click", () => {
    speedIndex = (speedIndex + 1) % SPEED_OPTIONS.length;
    const spd = SPEED_OPTIONS[speedIndex];
    player.setSpeed(spd);
    updateState({ speed: spd }, true);
    els["speed-label"].textContent = `${spd}x`;
  });

  els["repeat-btn"].addEventListener("click", () => {
    const cur = getState().repeat_mode;
    const next = REPEAT_CYCLE[(REPEAT_CYCLE.indexOf(cur) + 1) % REPEAT_CYCLE.length];
    updateState({ repeat_mode: next }, true);
    updateRepeatButtonState();
  });

  els["seek-slider"].addEventListener("input", () => (player.isSeeking = true));
  els["seek-slider"].addEventListener("change", (e) => {
    player.seekToPercent(Number(e.target.value));
    player.isSeeking = false;
  });

  els["volume-slider"].addEventListener("input", (e) => {
    const vol = Number(e.target.value);
    player.setVolume(vol);
    radio?.setVolume(vol);
    updateState({ volume: vol });
  });
  els["mute-btn"].addEventListener("click", () => {
    const vol = player.toggleMute();
    radio?.setVolume(vol);
    els["volume-slider"].value = String(vol);
    syncSliderFill(els["volume-slider"]);
    updateState({ volume: vol });
  });

  els["sleep-timer-btn"].addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("sleep");
  });
  els["sleep-popover"]?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-sleep-mins]");
    if (!btn) return;
    const val = btn.dataset.sleepMins;
    if (val === "end") {
      const next = !player.stopAfterSurah;
      player.setStopAfterSurah(next);
      showToast(next ? "سيتوقف التشغيل عند نهاية السورة" : "تم إلغاء الإيقاف آخر السورة");
    } else {
      const mins = Number(val) || 0;
      player.setStopAfterSurah(false);
      player.setSleepTimer(mins);
      showToast(mins > 0 ? `تم ضبط مؤقت النوم على ${toArabicDigits(mins)} دقيقة` : "تم إلغاء مؤقت النوم");
    }
    updateSleepPopoverStatus();
    closeAllDockPopovers();
  });

  els["cache-audio-btn"].addEventListener("click", (e) => {
    e.stopPropagation();
    openDockPopover("download");
  });

  els["dl-surah-search"]?.addEventListener("input", (e) => {
    dlSurahQuery = e.target.value;
    renderDownloadPopover();
  });

  const handlePickDownloadDir = async () => {
    try {
      const info = await player.pickDownloadFolder();
      if (info?.path) {
        updateState({ custom_download_dir: info.path }, true);
        await player.refreshCachedSurahs(getState().last_reciter_id);
        renderSidebar();
        updateCacheButtonState();
        renderDownloadPopover();
        renderSettingsModal();
        showToast(`تم تغيير مجلد الحفظ إلى: ${info.path}`);
      }
    } catch (err) {
      showToast(String(err));
    }
  };
  els["dl-pick-dir-btn"]?.addEventListener("click", handlePickDownloadDir);
  els["setting-pick-dir-btn"]?.addEventListener("click", handlePickDownloadDir);

  const handleOpenDownloadDir = async () => {
    if (invoke) await invoke("open_download_folder").catch((e) => showToast(String(e)));
  };
  els["dl-open-dir-btn"]?.addEventListener("click", handleOpenDownloadDir);
  els["setting-open-dir-btn"]?.addEventListener("click", handleOpenDownloadDir);

  els["setting-reset-dir-btn"]?.addEventListener("click", async () => {
    try {
      const info = await player.resetDownloadDirectory();
      updateState({ custom_download_dir: null }, true);
      await player.refreshCachedSurahs(getState().last_reciter_id);
      renderSettingsModal();
      renderDownloadPopover();
      showToast(`تمت استعادة المجلد الافتراضي: ${info?.path || ""}`);
    } catch (err) {
      showToast(String(err));
    }
  });

  els["setting-download-tafsir-btn"]?.addEventListener("click", async () => {
    if (!invoke) return showToast("متاح فقط داخل تطبيق سطح المكتب");
    const btn = els["setting-download-tafsir-btn"];
    btn.disabled = true;
    btn.textContent = "جاري التحميل...";
    try {
      const count = await invoke("download_all_tafsir");
      if (els["setting-tafsir-status"]) {
        els["setting-tafsir-status"].textContent = `محفوظ منه ${toArabicDigits(count)} من ١١٤ سورة`;
      }
      showToast("تم حفظ نص والتفسير الميسر لكل السور بدون إنترنت");
    } catch (err) {
      showToast(String(err));
    } finally {
      btn.disabled = false;
      btn.textContent = "تحميل التفسير كله";
    }
  });

  els["setting-autostart-toggle"]?.addEventListener("click", async () => {
    if (!invoke) return;
    const sw = els["setting-autostart-toggle"];
    const next = !sw.classList.contains("active");
    try {
      const enabled = await invoke("set_windows_autostart", { enabled: next });
      sw.classList.toggle("active", Boolean(enabled));
      sw.setAttribute("aria-checked", enabled ? "true" : "false");
      showToast(enabled ? "سيعمل أُنس تلقائيًا عند تشغيل Windows" : "تم إلغاء التشغيل التلقائي");
    } catch (err) {
      showToast(String(err));
    }
  });

  window.__TAURI__?.event?.listen?.("tafsir-offline-progress", (ev) => {
    const { done = 0, total = 114 } = ev.payload || {};
    if (els["setting-tafsir-status"]) {
      els["setting-tafsir-status"].textContent = `جاري الحفظ: ${toArabicDigits(done)} / ${toArabicDigits(total)} سورة`;
    }
  });

  const openReciters = () => {
    renderRecitersModal();
    els["reciter-modal"].classList.remove("hidden");
  };
  els["open-reciters-btn"].addEventListener("click", openReciters);
  els["player-reciter-btn"].addEventListener("click", openReciters);
  els["close-reciters-btn"].addEventListener("click", closeRecitersModal);
  els["reciter-modal"].addEventListener("click", (e) => {
    if (e.target === els["reciter-modal"]) closeRecitersModal();
  });
  let reciterSearchDebounce = 0;
  els["reciter-search"].addEventListener("input", (e) => {
    reciterSearchQuery = e.target.value;
    clearTimeout(reciterSearchDebounce);
    reciterSearchDebounce = setTimeout(renderRecitersModal, 120);
  });
  els["reciter-filters"].addEventListener("click", (e) => {
    const btn = e.target.closest("[data-filter]");
    if (!btn) return;
    reciterFilter = btn.dataset.filter;
    els["reciter-filters"].querySelectorAll("[data-filter]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    renderRecitersModal();
  });

  els["riwaya-filter"].addEventListener("change", (e) => {
    reciterRiwaya = e.target.value;
    renderRecitersModal();
  });

  els["era-filters"].addEventListener("click", (e) => {
    const btn = e.target.closest("[data-era]");
    if (!btn) return;
    reciterEra = btn.dataset.era;
    els["era-filters"].querySelectorAll("[data-era]").forEach((b) => {
      b.classList.toggle("active", b === btn);
    });
    renderRecitersModal();
  });

  els["reciter-full-only-btn"]?.addEventListener("click", () => {
    reciterFullOnly = !reciterFullOnly;
    els["reciter-full-only-btn"].classList.toggle("active", reciterFullOnly);
    renderRecitersModal();
  });

  const openSettings = async () => {
    await renderSettingsModal();
    els["settings-modal"].classList.remove("hidden");
  };
  const refreshAutoRotate = () => {
    stopAutoRotateBackground();
    if (getState().auto_rotate_bg) {
      startAutoRotateBackground(getState, async (nextBg) => {
        updateState({ background_id: nextBg.id }, true);
        await applyBackground(nextBg.id, getState().custom_background_path);
        if (!els["settings-modal"].classList.contains("hidden")) {
          renderSettingsModal();
        }
      });
    }
  };
  els["setting-auto-rotate-toggle"]?.addEventListener("click", () => {
    const next = !getState().auto_rotate_bg;
    updateState({ auto_rotate_bg: next }, true);
    refreshAutoRotate();
    renderSettingsModal();
    showToast(next ? "تم تفعيل التغيير التلقائي للخلفيات" : "تم إيقاف التغيير التلقائي للخلفيات");
  });
  els["setting-auto-rotate-interval"]?.addEventListener("change", (e) => {
    const secs = Number(e.target.value) || 120;
    updateState({ auto_rotate_secs: secs }, true);
    refreshAutoRotate();
  });

  els["open-settings-btn"].addEventListener("click", openSettings);
  els["close-settings-btn"].addEventListener("click", closeSettingsModal);
  els["settings-modal"].addEventListener("click", (e) => {
    if (e.target === els["settings-modal"]) closeSettingsModal();
  });

  els["open-help-btn"]?.addEventListener("click", () => openHelpModal("about"));
  els["close-help-btn"]?.addEventListener("click", closeHelpModal);
  els["help-modal"]?.addEventListener("click", (e) => {
    if (e.target === els["help-modal"]) closeHelpModal();
  });
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !els["help-modal"]?.classList.contains("hidden")) {
      closeHelpModal();
    }
  });
  document.querySelectorAll("[data-help-tab]").forEach((btn) => {
    btn.addEventListener("click", () => openHelpModal(btn.dataset.helpTab || "about"));
  });
  els["custom-bg-input"].addEventListener("click", async (e) => {
    if (window.__UNS_TARGET__ !== "linux" || !invoke) return;
    e.preventDefault();
    try {
      const savedPath = await invoke("pick_custom_background");
      if (!savedPath) return;
      updateState({ background_id: "custom", custom_background_path: savedPath }, true);
      await applyBackground("custom", savedPath);
      await renderSettingsModal();
      showToast("تم تعيين خلفيتك المخصصة");
    } catch (err) {
      showToast(`تعذر تحميل الخلفية: ${err}`);
    }
  });
  els["custom-bg-input"].addEventListener("change", async (e) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const savedPath = await uploadCustomBackground(file);
      updateState({ background_id: "custom", custom_background_path: savedPath }, true);
      await applyBackground("custom", savedPath);
      await renderSettingsModal();
      showToast("تم تعيين خلفيتك المخصصة");
    } catch (err) {
      showToast(`تعذر تحميل الصورة: ${err}`);
    } finally {
      e.target.value = "";
    }
  });

  els["setting-glass-slider"].addEventListener("input", (e) => {
    const val = Number(e.target.value);
    const pct = Math.round(val * 100);
    els["setting-glass-val"].textContent = `${pct}%`;
    applyVisualPreferences({ glassIntensity: val, bgBrightness: getState().bg_brightness });
    updateState({ glass_intensity: val });
  });
  els["setting-bg-slider"].addEventListener("input", (e) => {
    const val = Number(e.target.value);
    els["setting-bg-val"].textContent = `${Math.round(val * 100)}%`;
    applyVisualPreferences({ glassIntensity: getState().glass_intensity, bgBrightness: val });
    updateState({ bg_brightness: val });
  });
  els["setting-font-slider"].addEventListener("input", (e) => {
    applyFontScale(Number(e.target.value));
  });
  els["setting-subtitle-toggle"].addEventListener("click", () => {
    const next = !getState().show_subtitle_ayah;
    updateState({ show_subtitle_ayah: next }, true);
    updateSubtitleSwitchUI(next);
    sfx.toggle(next);
    if (!next) {
      els["ayah-subtitle-bar"].classList.add("hidden");
    }
  });

  els["setting-sfx-toggle"]?.addEventListener("click", () => {
    const next = !(getState().sfx_enabled !== false);
    updateState({ sfx_enabled: next }, true);
    sfx.setEnabled(next);
    updateSfxSwitchUI(next);
    if (next) sfx.toggle(true);
    publishNotchSync(true);
    showToast(next ? "تم تفعيل المؤثرات الصوتية الخفيفة" : "تم كتم المؤثرات الصوتية للواجهة");
  });

  els["setting-sfx-volume-slider"]?.addEventListener("input", (e) => {
    const vol = Math.max(0, Math.min(1, Number(e.target.value)));
    if (els["setting-sfx-volume-val"]) {
      els["setting-sfx-volume-val"].textContent = `${Math.round(vol * 100)}%`;
    }
    sfx.setVolume(vol);
    updateState({ sfx_volume: vol });
    publishNotchSync(false);
  });
  els["setting-sfx-volume-slider"]?.addEventListener("change", () => {
    sfx.tap();
    publishNotchSync(true);
  });

  els["setting-reset-layout-btn"]?.addEventListener("click", () => {
    resetAllCustomPositions();
    showToast("تمت إعادة الأزرار والبطاقات لمواضعها الافتراضية");
  });

  els["setting-notch-toggle"]?.addEventListener("click", () => {
    const next = !(getState().notch_enabled !== false);
    updateState({ notch_enabled: next }, true);
    updateNotchSwitchUI(next);
    sfx.toggle(next);
    invoke?.("set_notch_visible", { visible: next && !els["app-shell"]?.classList.contains("zen-mode") }).catch(() => {});
    if (next) publishNotchSync(true);
    showToast(next ? "تم تفعيل الجزيرة التفاعلية أعلى الشاشة" : "تم إخفاء الجزيرة التفاعلية");
  });
  els["setting-notch-autohide-toggle"]?.addEventListener("click", () => {
    const next = !(getState().notch_autohide !== false);
    updateState({ notch_autohide: next }, true);
    updateNotchAutohideSwitchUI(next);
    sfx.toggle(next);
    publishNotchSync(true);
    showToast(next ? "سيختفي الشريط العلوي تلقائيًا ليترك قطرة لطيفة" : "سيظل الشريط العلوي ظاهرًا دائمًا");
  });

  els["bg-media-filters"]?.addEventListener("click", (e) => {
    const btn = e.target.closest("[data-bg-media]");
    if (!btn) return;
    const mode = btn.dataset.bgMedia || "all";
    updateState({ auto_rotate_media: mode }, true);
    refreshAutoRotate();
    renderSettingsModal();
    const labelMap = { all: "عرض الصور والفيديوهات", videos: "عرض الفيديوهات فقط", photos: "عرض الصور فقط" };
    showToast(labelMap[mode] || "تم تحديث نوع العرض");
  });

  els["setting-sync-offset-slider"]?.addEventListener("input", (e) => {
    applySyncOffsetMs(Number(e.target.value), false);
  });
  els["setting-sync-offset-slider"]?.addEventListener("change", (e) => {
    applySyncOffsetMs(Number(e.target.value), true);
  });
  const nudgeSync = (delta) => {
    const cur = getState().sync_offset_ms ?? 75;
    const clean = applySyncOffsetMs(cur + delta, true);
    showToast(`توقيت التزامن: ${formatSyncOffsetLabel(clean)}`);
  };
  els["setting-sync-earlier-btn"]?.addEventListener("click", () => nudgeSync(-100));
  els["setting-sync-later-btn"]?.addEventListener("click", () => nudgeSync(100));
  els["setting-sync-reset-btn"]?.addEventListener("click", () => {
    const clean = applySyncOffsetMs(75, true);
    showToast(`تمت إعادة ضبط التزامن (${formatSyncOffsetLabel(clean)})`);
  });
  els["zen-sync-earlier-btn"]?.addEventListener("click", () => nudgeSync(-100));
  els["zen-sync-later-btn"]?.addEventListener("click", () => nudgeSync(100));

  els["setting-low-ram-toggle"]?.addEventListener("click", async () => {
    const next = !Boolean(getState().low_ram_mode);
    updateState({ low_ram_mode: next }, true);
    applyOptionalFeatureToggles(getState());
    sfx.toggle(next);
    const st = getState();
    await applyBackground(st.background_id, st.custom_background_path, { lowRamMode: next });
    showToast(
      next
        ? "تم تفعيل وضع توفير الرامات الخفيف فورًا"
        : "تمت العودة للوضع الكامل مع الخلفيات المتحركة"
    );
  });

  els["setting-lock-media-toggle"]?.addEventListener("click", () => {
    const next = !(getState().lock_screen_controls_enabled !== false);
    updateState({ lock_screen_controls_enabled: next }, true);
    applyOptionalFeatureToggles(getState());
    sfx.toggle(next);
    publishNotchSync(true);
    showToast(next ? "تم تفعيل بطاقة أُنس على شاشة القفل Windows" : "تم إيقاف بطاقة شاشة القفل");
  });
  els["open-ambient-lock-btn"]?.addEventListener("click", () => {
    els["settings-modal"]?.classList.add("hidden");
    setAmbientLockOpen(true);
  });
  els["close-ambient-lock-btn"]?.addEventListener("click", () => setAmbientLockOpen(false));
  els["ambient-lock-play-btn"]?.addEventListener("click", () => {
    if (radio?.active) { radio.stop(); renderPlayerMetadata(); } else { player?.togglePlayPause(); }
    setTimeout(updateAmbientLockScreen, 80);
  });
  els["ambient-lock-prev-btn"]?.addEventListener("click", () => {
    const cur = getState().last_surah || 1;
    selectSurah(cur > 1 ? cur - 1 : 114, true);
  });
  els["ambient-lock-next-btn"]?.addEventListener("click", () => {
    const cur = getState().last_surah || 1;
    selectSurah(cur < 114 ? cur + 1 : 1, true);
  });
  els["setting-breathing-toggle"]?.addEventListener("click", () => {
    const next = !getState().breathing_focus_enabled;
    updateState({ breathing_focus_enabled: next }, true);
    applyOptionalFeatureToggles(getState());
    sfx.toggle(next);
    showToast(next ? "تم تفعيل هالة التنفس والسكينة" : "تم إيقاف هالة التنفس");
  });
  els["setting-progress-ring-toggle"]?.addEventListener("click", () => {
    const next = !(getState().ayah_progress_ring_enabled !== false);
    updateState({ ayah_progress_ring_enabled: next }, true);
    applyOptionalFeatureToggles(getState());
    sfx.toggle(next);
  });
  els["setting-zen-sync-toggle"]?.addEventListener("click", () => {
    const next = !(getState().zen_sync_controls_enabled !== false);
    updateState({ zen_sync_controls_enabled: next }, true);
    applyOptionalFeatureToggles(getState());
    sfx.toggle(next);
  });

  // Subtle global tactile click sound for UI controls
  document.addEventListener("click", (e) => {
    if (e.target.closest(".ios-switch, #bio-prev-btn, #bio-next-btn, #zen-mode-btn")) return;
    if (e.target.closest("button, .sidebar-tab, .variant-chip, .surah-chip, .bg-option-card")) {
      sfx.tap();
    }
  });

  window.__TAURI__?.event?.listen?.("uns:notch-action", (ev) => {
    handleNotchAction(ev.payload);
  });
  if (notchBroadcast) {
    notchBroadcast.onmessage = (ev) => handleNotchAction(ev.data);
  }

  document.addEventListener("input", (e) => {
    if (e.target?.classList?.contains("liquid-slider")) {
      syncSliderFill(e.target);
    }
  });

  els["close-tafsir-btn"].addEventListener("click", () => els["tafsir-modal"].classList.add("hidden"));
  els["tafsir-modal"].addEventListener("click", (e) => {
    if (e.target === els["tafsir-modal"]) els["tafsir-modal"].classList.add("hidden");
  });
  els["tafsir-play-from-btn"].addEventListener("click", async () => {
    if (!activeTafsirTarget) return;
    const { surahNum, ayahNum } = activeTafsirTarget;
    if (surahNum !== getState().last_surah) {
      await selectSurah(surahNum, true);
    }
    const startMs = player?.getAyahStartMs(ayahNum);
    if (startMs !== null) {
      player.seekToMs(startMs);
    }
    if (player.audio.paused) {
      player.audio.play().catch(() => {});
    }
    els["tafsir-modal"].classList.add("hidden");
  });
  els["tafsir-bookmark-btn"].addEventListener("click", () => {
    if (!activeTafsirTarget) return;
    const added = toggleBookmark(activeTafsirTarget.surahNum, activeTafsirTarget.ayahNum);
    els["tafsir-bookmark-btn"].textContent = added ? "إزالة العلامة ★" : "إضافة علامة مرجعية ☆";
    els["tafsir-bookmark-btn"].classList.toggle("active", added);
    if (added) sfx.complete();
    renderReader();
    showToast(added ? "تم حفظ العلامة المرجعية" : "تمت إزالة العلامة المرجعية");
  });

  els["khatma-start-btn"].addEventListener("click", () => {
    const customDays = Number(els["khatma-custom-days"]?.value || 0);
    const days = customDays >= 1 ? Math.min(1000, Math.round(customDays)) : (Number(els["khatma-days-select"].value) || 30);
    const mode = els["khatma-mode-select"]?.value || "listen";
    updateState({ khatma: { days, mode, start_day: todayEpochDay(), done_days: [] } }, true);
    renderKhatmaPanel();
    showToast(`تم إنشاء خطة ختمة (${mode === "read" ? "قراءة" : "استماع"}) في ${toArabicDigits(days)} يومًا`);
  });

  els["hifz-start-btn"].addEventListener("click", async () => {
    const surahNum = Number(els["hifz-surah-select"].value) || 1;
    const fromAyah = Number(els["hifz-from-input"].value) || 1;
    const toAyah = Number(els["hifz-to-input"].value) || 7;
    const ayahRepeat = Number(els["hifz-repeat-select"].value) || 3;
    const pauseSeconds = Number(els["hifz-pause-select"].value) || 0;

    if (surahNum !== getState().last_surah) {
      await selectSurah(surahNum, false);
    }
    const timings = player.getNormalizedAyahTimings();
    if (timings.length === 0) {
      showToast("اختر قارئًا يدعم التتبع (كلمة بكلمة أو تتبع الآيات) لتفعيل مُدرّب الحفظ");
      return;
    }

    hifz.configure({ surah: surahNum, fromAyah, toAyah, ayahRepeat, pauseSeconds });
    if (hifz.start(timings)) {
      await player.audio.play();
      els["hifz-start-btn"].classList.add("hidden");
      els["hifz-stop-btn"].classList.remove("hidden");
    }
  });
  els["hifz-stop-btn"].addEventListener("click", () => {
    hifz.stop();
    player.audio.pause();
    els["hifz-start-btn"].classList.remove("hidden");
    els["hifz-stop-btn"].classList.add("hidden");
  });
  els["hifz-hide-btn"].addEventListener("click", () => {
    const hidden = els["hifz-ayah-preview"].classList.toggle("is-hidden-text");
    els["hifz-hide-btn"].classList.toggle("active", hidden);
  });
  els["hifz-mark-mem-btn"]?.addEventListener("click", () => {
    const sNum = Number(els["hifz-surah-select"].value) || 1;
    const a0 = Number(els["hifz-from-input"].value) || 1;
    const a1 = Number(els["hifz-to-input"].value) || 7;
    addMemorizedRange(sNum, a0, a1);
    renderHifzPanel();
    showToast(`تم تسجيل حفظ الآيات ${toArabicDigits(a0)}–${toArabicDigits(a1)}`);
  });
  els["hifz-download-surah-btn"]?.addEventListener("click", async () => {
    const sNum = Number(els["hifz-surah-select"].value) || 1;
    const rec = getReciterById(getState().last_reciter_id);
    try {
      await player.startOrResumeDownload(rec, sNum);
      renderSidebar();
      updateCacheButtonState();
      showToast(`تم حفظ ${getSurahByNumber(sNum)?.name || ""} للتدريب بدون إنترنت`);
    } catch (err) {
      showToast(String(err));
    }
  });
  document.querySelectorAll(".hifz-speed-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      const spd = Number(btn.dataset.hifzSpeed) || 1;
      player.setSpeed(spd);
      updateState({ speed: spd }, true);
      if (els["speed-label"]) els["speed-label"].textContent = `${spd}x`;
      document.querySelectorAll(".hifz-speed-pill").forEach((b) => b.classList.toggle("active", b === btn));
    });
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "F11") {
      e.preventDefault();
      setZenMode(!els["app-shell"]?.classList.contains("zen-mode"));
      return;
    }
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      if (!els["ambient-lock-screen"]?.classList.contains("hidden")) {
        setAmbientLockOpen(false);
        return;
      }
      if (!els["tafsir-modal"]?.classList.contains("hidden")) {
        els["tafsir-modal"].classList.add("hidden");
        return;
      }
      if (!els["playlist-modal"]?.classList.contains("hidden")) {
        els["playlist-modal"].classList.add("hidden");
        return;
      }
      if (!els["help-modal"]?.classList.contains("hidden")) {
        closeHelpModal();
        return;
      }
      if (!els["settings-modal"]?.classList.contains("hidden")) {
        closeSettingsModal();
        return;
      }
      if (!els["reciter-modal"]?.classList.contains("hidden")) {
        closeRecitersModal();
        return;
      }
      const jumpSheet = document.getElementById("m3d-jump-sheet");
      if (jumpSheet && !jumpSheet.classList.contains("hidden")) {
        jumpSheet.classList.add("hidden");
        return;
      }
      if (!els["phone-more-sheet"]?.classList.contains("hidden")) {
        closePhoneMoreSheet();
        return;
      }
      if (!els["phone-now-playing-sheet"]?.classList.contains("hidden")) {
        closePhoneNowPlaying();
        return;
      }
      if (activeDockPopover) {
        closeAllDockPopovers();
        return;
      }
      if (els["app-shell"]?.classList.contains("zen-mode")) {
        setZenMode(false);
        return;
      }
      if (els["app-shell"]?.classList.contains("drawer-open")) {
        els["app-shell"].classList.remove("drawer-open");
        els["toggle-sidebar-btn"]?.classList.remove("active");
        return;
      }
      if (
        document.documentElement.dataset.deviceClass === "tv" &&
        els["home-panel"]?.classList.contains("hidden")
      ) {
        switchWorkspaceMode("home");
      }
      return;
    }
    const activeTag = document.activeElement?.tagName;
    if (activeTag === "INPUT" || activeTag === "SELECT" || activeTag === "TEXTAREA") return;

    if ((e.code === "Space" && activeTag !== "BUTTON") || e.key === "k" || e.key === "K") {
      e.preventDefault();
      if (radio?.active) {
        radio.stop();
        renderPlayerMetadata();
      } else {
        player.togglePlayPause();
      }
    } else if (e.key === "ArrowRight") {
      if (document.documentElement.dataset.platform === "tv") return;
      e.preventDefault();
      if (!els["mushaf3d-panel"]?.classList.contains("hidden")) {
        mushaf3d?.stepPage(-1);
        return;
      }
      if (!radio?.active) player.seekBy(10);
    } else if (e.key === "ArrowLeft") {
      if (document.documentElement.dataset.platform === "tv") return;
      e.preventDefault();
      if (!els["mushaf3d-panel"]?.classList.contains("hidden")) {
        mushaf3d?.stepPage(1);
        return;
      }
      if (!radio?.active) player.seekBy(-10);
    } else if (e.key === "m" || e.key === "M" || e.key === "ة") {
      els["mute-btn"]?.click();
    } else if (e.key === "ArrowUp") {
      if (document.documentElement.dataset.platform === "tv") return;
      e.preventDefault();
      const nextVol = Math.min(1, Number(((getState().volume ?? 0.85) + 0.05).toFixed(2)));
      player.setVolume(nextVol);
      radio?.setVolume(nextVol);
      if (els["volume-slider"]) {
        els["volume-slider"].value = String(nextVol);
        syncSliderFill(els["volume-slider"]);
      }
      updateState({ volume: nextVol });
    } else if (e.key === "ArrowDown") {
      if (document.documentElement.dataset.platform === "tv") return;
      e.preventDefault();
      const nextVol = Math.max(0, Number(((getState().volume ?? 0.85) - 0.05).toFixed(2)));
      player.setVolume(nextVol);
      radio?.setVolume(nextVol);
      if (els["volume-slider"]) {
        els["volume-slider"].value = String(nextVol);
        syncSliderFill(els["volume-slider"]);
      }
      updateState({ volume: nextVol });
    } else if (e.key === "f" || e.key === "F" || e.key === "ب") {
      setZenMode(!els["app-shell"].classList.contains("zen-mode"));
    }
  });
}

async function bootstrap() {
  cacheElements();
  const state = await initState();

  applyUiTheme(state.ui_theme || "liquid_glass");
  applyOptionalFeatureToggles(state);
  applyVisualPreferences({
    glassIntensity: state.glass_intensity ?? 0.55,
    bgBrightness: state.bg_brightness ?? 0.92,
  });
  await applyBackground(state.background_id, state.custom_background_path, {
    lowRamMode: Boolean(state.low_ram_mode),
  });
  if (state.auto_rotate_bg) {
    startAutoRotateBackground(getState, async (nextBg) => {
      updateState({ background_id: nextBg.id }, true);
      const curSt = getState();
      await applyBackground(nextBg.id, curSt.custom_background_path, {
        lowRamMode: Boolean(curSt.low_ram_mode),
      });
    });
  }
  const lockedTargetInit = getLockedAppTarget();
  const dcInit = detectDeviceClass();
  const isAndroidBuild =
    lockedTargetInit === "mobile" ||
    lockedTargetInit === "tablet" ||
    lockedTargetInit === "tv" ||
    window.__UNS_ANDROID_APP__ === true ||
    window.__UNS_ANDROID_TV__ === true;
  if (!window.__TAURI__ || lockedTargetInit === "linux") {
    document.documentElement.classList.add("is-non-desktop-app");
  }
  if (isAndroidBuild) {
    document.documentElement.classList.add("is-android-photo-only");
    const bgTitleEl = document.querySelector("#settings-modal .settings-section-title");
    if (bgTitleEl && bgTitleEl.textContent?.includes("فيديو")) {
      bgTitleEl.textContent = "الخلفيات والصور عالية الدقة (٧ أقسام بدون علامات مائية)";
    }
    const uploadLbl = document.querySelector('label[for="custom-bg-input"] span');
    if (uploadLbl) uploadLbl.textContent = "رفع صورة خلفية";
    const uploadInput = document.getElementById("custom-bg-input");
    if (uploadInput) uploadInput.setAttribute("accept", "image/jpeg,image/png,image/webp");
  }
  const isTouchOrTv =
    dcInit === "phone" ||
    dcInit === "tv" ||
    Boolean(window.matchMedia?.("(pointer: coarse)")?.matches);
  applyFontScale(state.font_scale || 1.0);
  if (isTouchOrTv) {
    getWebGLGlassEngine()?.setPreferences?.({ lowRamMode: true });
    document.documentElement.classList.add("mobile-perf-mode");
  } else {
    if (!getWebGLGlassEngine()?.gl) {
      initLiquidGlassEngine();
    }
    initInteractiveGlassPhysics();
  }

  surahs = await loadQuranData();
  readerSurah = state.last_surah || 1;
  if (typeof recitersMod.normalizeLegacyReciterId === "function") {
    const migratedReciterId = recitersMod.normalizeLegacyReciterId(state.last_reciter_id);
    if (migratedReciterId && migratedReciterId !== state.last_reciter_id) {
      updateState({ last_reciter_id: migratedReciterId }, true);
    }
  }
  visualizer = new ReactiveAudioVisualizer(els["audio-visualizer-canvas"], els["player-card"]);

  radio = new CairoQuranRadio({
    onStateChange: ({ active, playing, buffering }) => {
      els["radio-toggle-btn"].classList.toggle("active", active);
      if (active) {
        els["play-icon"].classList.toggle("hidden", playing || buffering);
        els["pause-icon"].classList.toggle("hidden", !(playing || buffering));
        els["play-pause-btn"].classList.toggle("is-loading", Boolean(buffering));
        els["surah-art-badge"].classList.toggle("is-playing", playing);
        els["audio-visualizer"].classList.toggle("is-playing", playing);
        document.body.classList.toggle("is-playing", playing);
        visualizer?.setPlaying(playing, null);
        renderPlayerMetadata();
      } else if (player.audio.paused) {
        els["play-icon"].classList.remove("hidden");
        els["pause-icon"].classList.add("hidden");
        els["play-pause-btn"].classList.remove("is-loading");
        els["surah-art-badge"].classList.remove("is-playing");
        els["audio-visualizer"].classList.remove("is-playing");
        document.body.classList.remove("is-playing");
        visualizer?.setPlaying(false, null);
        els["time-elapsed"].textContent = formatTime(player.audio.currentTime);
        const dur = player.audio.duration || 0;
        els["time-remaining"].textContent = `-${formatTime(Math.max(0, dur - player.audio.currentTime))}`;
        els["seek-slider"].value = dur > 0 ? String((player.audio.currentTime / dur) * 100) : "0";
      }
    },
    onError: (msg) => showToast(msg),
  });
  radio.setVolume(state.volume);

  hifz = new HifzTrainer({
    onSeekMs: (ms) => player.seekToMs(ms),
    onPauseAudio: () => player.audio.pause(),
    onResumeAudio: () => player.audio.play(),
    onStatusChange: (status) => {
      if (!status) {
        els["hifz-status-badge"].textContent = "تم إيقاف جلسة الحفظ";
        return;
      }
      const surah = getSurahByNumber(status.surah);
      const ayahObj = surah?.ayahs.find((a) => a.n === status.currentAyah);
      els["hifz-status-badge"].textContent = `آية ${toArabicDigits(status.currentAyah)} — التكرار ${toArabicDigits(status.currentRep)} من ${toArabicDigits(status.ayahRepeat)}`;
      if (ayahObj) {
        els["hifz-ayah-preview"].textContent = `${formatAyahText(status.surah, ayahObj)} ﴿${toArabicDigits(ayahObj.n)}﴾`;
      }
    },
  });

  player = new QuranAudioPlayer({
    onLoadingStateChange: (loading) => {
      els["play-pause-btn"].classList.toggle("is-loading", Boolean(loading));
    },
    onPlayStateChange: (playing) => {
      els["play-icon"].classList.toggle("hidden", playing);
      els["pause-icon"].classList.toggle("hidden", !playing);
      els["surah-art-badge"].classList.toggle("is-playing", playing);
      els["audio-visualizer"].classList.toggle("is-playing", playing);
      document.body.classList.toggle("is-playing", playing);
      visualizer?.setPlaying(playing, player.audio);
      updatePhonePlayerSync();
      renderTvNowPlaying();
      if (!els["home-panel"]?.classList.contains("hidden")) {
        renderReciterBioCarousel();
      }
    },
    onSyncFrame: (current, duration) => {
      if (player.getSyncMode() === "none" && duration > 0 && !radio?.active) {
        const surah = getSurahByNumber(getState().last_surah);
        const est = getPlayerEstimatedAyah(surah, current);
        if (est && est.ayahNum !== lastActiveAyah) {
          highlightSyncedAyah(est.ayahNum, null, false);
        }
      }
    },
    onTimeUpdate: (current, duration) => {
      const elapsedStr = formatTime(current);
      const remaining = duration > 0 ? Math.max(0, duration - current) : 0;
      const pct = duration > 0 ? (current / duration) * 100 : 0;
      els["time-elapsed"].textContent = elapsedStr;
      els["time-remaining"].textContent = `-${formatTime(remaining)}`;
      els["seek-slider"].value = duration > 0 ? String(pct) : "0";
      syncSliderFill(els["seek-slider"]);
      if (els["ayah-progress-strip-fill"]) {
        els["ayah-progress-strip-fill"].style.width = `${duration > 0 ? pct.toFixed(2) : 0}%`;
      }
      if (els["phone-mini-progress-fill"]) {
        els["phone-mini-progress-fill"].style.width = `${duration > 0 ? pct.toFixed(2) : 0}%`;
      }
      if (els["phone-np-seek"] && !player.isSeeking) {
        els["phone-np-seek"].value = duration > 0 ? String(pct) : "0";
        syncSliderFill(els["phone-np-seek"]);
      }
      if (els["phone-np-elapsed"]) els["phone-np-elapsed"].textContent = elapsedStr;
      if (els["phone-np-remaining"]) els["phone-np-remaining"].textContent = `-${formatTime(remaining)}`;
      if (els["tv-np-progress-fill"]) {
        els["tv-np-progress-fill"].style.width = `${duration > 0 ? pct.toFixed(2) : 0}%`;
      }
      if (els["tv-np-time-elapsed"]) els["tv-np-time-elapsed"].textContent = elapsedStr;
      if (els["tv-np-time-remaining"]) els["tv-np-time-remaining"].textContent = `-${formatTime(remaining)}`;
      if (Math.floor(current) % 5 === 0) {
        updateState({ last_position_secs: current });
      }
      if (player.getSyncMode() === "none" && duration > 0 && !radio?.active) {
        const surah = getSurahByNumber(getState().last_surah);
        const est = getPlayerEstimatedAyah(surah, current);
        if (est) {
          if (est.ayahNum !== lastActiveAyah) {
            highlightSyncedAyah(est.ayahNum, null, false);
          } else if (els["app-shell"]?.classList.contains("zen-mode")) {
            updateFullscreenAyahDisplay(est.ayahNum, null);
          }
        }
      }
      hifz.onPlaybackTimeMs(current * 1000);
      publishNotchSync(false);
    },
    onSurahAdjusted: (adjustedSurah) => {
      readerSurah = adjustedSurah;
      updateState({ last_surah: adjustedSurah, last_position_secs: 0 }, true);
      renderReader();
      renderPlayerMetadata();
    },
    onSyncMetadataLoaded: (mode) => updateSyncStatusPill(mode),
    onSyncUpdate: (ayahNum, wordNum, segMaxWord = 0) => {
      highlightSyncedAyah(ayahNum, wordNum, false, segMaxWord);
    },
    onEnded: () => {
      if (hifz.active) return;
      const curState = getState();
      if (curState.repeat_mode === "surah") {
        player.audio.currentTime = 0;
        player.audio.play();
      } else if (curState.repeat_mode === "auto_next") {
        if (activePlaylistQueue && activePlaylistQueue.surahs.length > 0) {
          const idx = activePlaylistQueue.surahs.indexOf(curState.last_surah);
          const nextInPl = activePlaylistQueue.surahs[(idx + 1) % activePlaylistQueue.surahs.length];
          selectSurah(nextInPl, true);
        } else {
          const next = curState.last_surah < 114 ? curState.last_surah + 1 : 1;
          selectSurah(next, true);
        }
      }
    },
    onDownloadProgress: (reciterId, surah, progress, meta = null) => {
      const curState = getState();
      if (reciterId === curState.last_reciter_id && surah === curState.last_surah) {
        updateCacheButtonState(progress, meta);
      }
      if (activeDockPopover === "download") {
        renderDownloadPopover();
      }
    },
    onSleepTick: (val) => {
      const isEnd = val === "end";
      const mins = Number(val) || 0;
      const active = isEnd || mins > 0;
      if (els["sleep-timer-label"]) {
        els["sleep-timer-label"].textContent = isEnd ? "سورة" : mins > 0 ? `${toArabicDigits(mins)}` : "";
        els["sleep-timer-label"].classList.toggle("hidden", !active);
      }
      els["sleep-timer-btn"]?.classList.toggle("active", active);
      updateSleepPopoverStatus();
    },
    onSleepFade: (ratio) => ambient.fade(ratio),
    onSleepExpired: () => {
      sleepIndex = 0;
      ambient.fade(1);
      if (radio?.active) radio.stop();
      showToast("انتهى مؤقت النوم وتم إيقاف التلاوة");
    },
    onError: (msg) => showToast(msg),
  });

  player.setVolume(state.volume);
  player.setSpeed(state.speed || 1.0);
  player.setSyncOffsetMs(state.sync_offset_ms ?? 75);
  player.setSurahAyahsProvider((n) => getSurahByNumber(n)?.ayahs || []);

  mushaf3d = new Mushaf3DController({
    onAyahPlay: async (s, a) => {
      if (radio?.active) {
        radio.stop();
        renderPlayerMetadata();
      }
      await selectSurah(s, false);
      const ms = player.getAyahStartMs(a);
      if (ms !== null && ms !== undefined) player.seekToMs(ms);
      player.audio?.play?.().catch?.(() => {});
    },
  });
  mushaf3d.init(surahs);
  const m3dStartSurah = getSurahByNumber(state.last_surah);
  mushaf3d.goToPage(m3dStartSurah?.ayahs?.[0]?.p || 1);

  initTvAndMobileSupport({
    switchView: (view) => switchWorkspaceMode(view),
    toggleSidebar: () => els["toggle-sidebar-btn"]?.click(),
    openHelp: () => openHelpModal("about"),
    openMoreSheet: () => openPhoneMoreSheet(),
    onDeviceClassChange: () => {
      renderHomePanel();
      updatePhonePlayerSync();
      mushaf3d?.renderSpread?.();
    },
    togglePlayPause: () => {
      if (radio?.active) {
        radio.stop();
        renderPlayerMetadata();
      } else {
        player?.togglePlayPause();
      }
    },
    toggleRadio: () => els["radio-toggle-btn"]?.click(),
    stepSurah: (dir) => {
      const cur = getState().last_surah || 1;
      const next = dir > 0 ? (cur < 114 ? cur + 1 : 1) : cur > 1 ? cur - 1 : 114;
      selectSurah(next, true);
    },
    toggleZen: () => setZenMode(!els["app-shell"]?.classList.contains("zen-mode")),
    handleBack: () => {
      if (!els["ambient-lock-screen"]?.classList.contains("hidden")) {
        setAmbientLockOpen(false);
        return true;
      }
      if (!els["tafsir-modal"]?.classList.contains("hidden")) {
        els["tafsir-modal"].classList.add("hidden");
        return true;
      }
      if (!els["playlist-modal"]?.classList.contains("hidden")) {
        els["playlist-modal"].classList.add("hidden");
        return true;
      }
      if (!els["help-modal"]?.classList.contains("hidden")) {
        closeHelpModal();
        return true;
      }
      if (!els["settings-modal"]?.classList.contains("hidden")) {
        closeSettingsModal();
        return true;
      }
      if (!els["reciter-modal"]?.classList.contains("hidden")) {
        closeRecitersModal();
        return true;
      }
      const jumpSheet = document.getElementById("m3d-jump-sheet");
      if (jumpSheet && !jumpSheet.classList.contains("hidden")) {
        jumpSheet.classList.add("hidden");
        return true;
      }
      if (!els["phone-more-sheet"]?.classList.contains("hidden")) {
        closePhoneMoreSheet();
        return true;
      }
      if (!els["phone-now-playing-sheet"]?.classList.contains("hidden")) {
        closePhoneNowPlaying();
        return true;
      }
      if (activeDockPopover) {
        closeAllDockPopovers();
        return true;
      }
      if (els["app-shell"]?.classList.contains("zen-mode")) {
        setZenMode(false);
        return true;
      }
      if (els["app-shell"]?.classList.contains("drawer-open")) {
        els["app-shell"].classList.remove("drawer-open");
        els["toggle-sidebar-btn"]?.classList.remove("active");
        return true;
      }
      if (els["home-panel"]?.classList.contains("hidden")) {
        switchWorkspaceMode("home");
        return true;
      }
      return false;
    },
  });

  const isAndroidWebViewHost =
    window.location.hostname === "uns.local" ||
    window.__UNS_ANDROID_APP__ === true ||
    window.__UNS_ANDROID_TV__ === true;

  if ("serviceWorker" in navigator) {
    if (isAndroidWebViewHost) {
      navigator.serviceWorker
        .getRegistrations()
        .then((regs) => Promise.all(regs.map((r) => r.unregister())))
        .catch(() => {});
    } else if (!window.__TAURI__) {
      navigator.serviceWorker.register("./sw.js").catch(() => {});
    }
  }

  const urlParams = new URLSearchParams(window.location.search);
  const initialView = urlParams.get("view");
  const openHelpQuery = urlParams.get("help");
  const helpTabQuery = urlParams.get("tab") || "about";
  applySyncOffsetMs(state.sync_offset_ms ?? 75, false);
  window.__TAURI__?.event?.listen?.("smtc-media-command", (ev) => {
    const cmd = ev?.payload;
    if (cmd === "play") {
      if (player?.audio?.paused) player.togglePlayPause();
    } else if (cmd === "pause") {
      if (radio?.active) radio.stop();
      else if (!player?.audio?.paused) player.togglePlayPause();
    } else if (cmd === "toggle") {
      if (radio?.active) radio.stop();
      else player?.togglePlayPause();
    } else if (cmd === "next") {
      const cur = getState().last_surah || 1;
      selectSurah(cur < 114 ? cur + 1 : 1, true);
    } else if (cmd === "previous") {
      const cur = getState().last_surah || 1;
      selectSurah(cur > 1 ? cur - 1 : 114, true);
    }
  }).catch(() => {});
  els["volume-slider"].value = String(state.volume);
  syncSliderFill(els["volume-slider"]);
  syncSliderFill(els["seek-slider"]);

  bindUIEvents();
  sfx.setEnabled(state.sfx_enabled !== false);
  sfx.setVolume(state.sfx_volume ?? 0.85);
  sfx.setQuietCheck(() => Boolean(radio?.active ? radio.isPlaying : !player?.audio?.paused));
  if (els["setting-sfx-volume-slider"]) {
    const sv = state.sfx_volume ?? 0.85;
    els["setting-sfx-volume-slider"].value = String(sv);
    syncSliderFill(els["setting-sfx-volume-slider"]);
    if (els["setting-sfx-volume-val"]) {
      els["setting-sfx-volume-val"].textContent = `${Math.round(sv * 100)}%`;
    }
  }
  initDragArrange({ getState, updateState });
  renderSidebar();
  renderHomePanel();
  renderPlayerMetadata();
  updateTopbarPrayerPill();
  updateSfxSwitchUI(state.sfx_enabled !== false);
  updateNotchSwitchUI(state.notch_enabled !== false);
  updateNotchAutohideSwitchUI(state.notch_autohide !== false);
  setInterval(updateTopbarPrayerPill, 30000);
  publishNotchSync(true);

  const startView =
    initialView && ["home", "reader", "mushaf3d", "khatma", "hifz", "prayer", "tv-now"].includes(initialView)
      ? initialView
      : "home";
  switchWorkspaceMode(startView);
  if (openHelpQuery === "1") {
    openHelpModal(helpTabQuery);
  }

  // Bind cross-platform GitHub Release update UI & Android MediaSession controls
  document.getElementById("update-banner-download-btn")?.addEventListener("click", () => {
    if (latestAvailableUpdate?.downloadUrl) {
      openExternalReleaseUrl(latestAvailableUpdate.downloadUrl);
    }
  });
  document.getElementById("update-banner-notes-btn")?.addEventListener("click", () => {
    if (latestAvailableUpdate?.releaseUrl) {
      openExternalReleaseUrl(latestAvailableUpdate.releaseUrl);
    }
  });
  document.getElementById("update-banner-close-btn")?.addEventListener("click", () => {
    if (latestAvailableUpdate?.version) {
      dismissUpdateVersion(latestAvailableUpdate.version);
    }
    document.getElementById("app-update-banner")?.classList.add("hidden");
  });
  document.getElementById("settings-check-update-btn")?.addEventListener("click", () => {
    runAppUpdateCheck(true);
  });
  document.getElementById("settings-download-update-btn")?.addEventListener("click", () => {
    if (latestAvailableUpdate?.downloadUrl) {
      openExternalReleaseUrl(latestAvailableUpdate.downloadUrl);
    }
  });
  document.getElementById("settings-open-support-btn")?.addEventListener("click", () => {
    closeSettingsModal();
    openHelpModal("support");
  });
  const copyTextSafe = async (txt) => {
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(txt);
        return true;
      }
    } catch {}
    try {
      const ta = document.createElement("textarea");
      ta.value = txt;
      ta.setAttribute("readonly", "");
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand("copy");
      ta.remove();
      return Boolean(ok);
    } catch {
      return false;
    }
  };
  document.querySelectorAll("[data-copy-text]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const val = btn.dataset.copyText || "";
      if (!val) return;
      const ok = await copyTextSafe(val);
      showToast(ok ? (btn.dataset.copyToast || "تم النسخ ✓") : "تعذر النسخ — حدد النص يدويًا");
    });
  });
  document.querySelectorAll("[data-open-support-url]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const url = btn.dataset.openSupportUrl || "";
      if (url !== "https://ipn.eg/S/titn.mw1/instapay/261qia") return;
      if (window.__UNS_TARGET__ === "linux" && invoke) {
        invoke("open_external_url", { url }).catch(() => window.open(url, "_blank", "noopener,noreferrer"));
        return;
      }
      const isAndroidHost =
        window.location.hostname === "uns.local" ||
        window.__UNS_ANDROID_APP__ === true ||
        window.__UNS_ANDROID_TV__ === true;
      if (isAndroidHost) {
        window.location.href = url;
      } else {
        window.open(url, "_blank", "noopener,noreferrer");
      }
    });
  });
  bindMediaSessionHandlers();

  if (dcInit === "tablet") {
    els["app-shell"]?.classList.remove("drawer-open");
    els["toggle-sidebar-btn"]?.classList.remove("active");
  }

  // Hydrate full remote reciter catalog & active track without blocking UI interaction
  await loadFullRecitersCatalog();
  if (typeof recitersMod.normalizeLegacyReciterId === "function") {
    const postCatalogId = recitersMod.normalizeLegacyReciterId(getState().last_reciter_id);
    if (postCatalogId && postCatalogId !== getState().last_reciter_id) {
      updateState({ last_reciter_id: postCatalogId }, true);
    }
  }
  const reciter = getReciterById(getState().last_reciter_id);
  renderPlayerMetadata();
  await player.loadTrack(reciter, getState().last_surah, false, getState().last_position_secs || 0);
  setTimeout(() => {
    runAppUpdateCheck(false);
  }, 2500);
}

document.addEventListener("DOMContentLoaded", () => {
  bootstrap().catch((err) => console.error("Failed to initialize Uns:", err));
});
