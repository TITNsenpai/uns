/**
 * Persistent state management backed by Tauri Rust storage commands.
 */
import * as recitersMod from "./reciters.js";

const invoke = window.__TAURI__?.core?.invoke;

const DEFAULT_STATE = {
  last_surah: 1,
  last_reciter_id: "118_118",
  last_position_secs: 0,
  volume: 0.85,
  speed: 1.0,
  repeat_mode: "auto_next",
  favorites: [1, 18, 36, 55, 67],
  favorite_reciters: ["118_118", "112_112"],
  playlists: [
    { id: "dawn", name: "تلاوات الفجر الهادئة", surahs: [1, 36, 55, 67, 78] },
    { id: "friday", name: "الكهف وسنن الجمعة", surahs: [18, 62, 87, 88] },
  ],
  bookmarks: [],
  background_id: "space_jwst_nebula",
  custom_background_path: null,
  glass_intensity: 0.55,
  bg_brightness: 0.92,
  auto_rotate_bg: false,
  auto_rotate_secs: 120,
  font_scale: 1.0,
  show_subtitle_ayah: true,
  khatma: null,
  hifz_memorized: {},
  hifz_review: {},
  track_resume: {},
  custom_download_dir: null,
  prayer_city: "cairo",
  notch_enabled: true,
  notch_autohide: true,
  sfx_enabled: true,
  sfx_volume: 0.85,
  custom_positions: {},
  ui_theme: "liquid_glass",
  auto_rotate_media: "all",
  sync_offset_ms: 75,
  lock_screen_controls_enabled: true,
  breathing_focus_enabled: false,
  ayah_progress_ring_enabled: true,
  zen_sync_controls_enabled: true,
  low_ram_mode: false,
};

const WEB_STORAGE_KEY = "uns_app_state_v2";
let currentState = { ...DEFAULT_STATE };
let saveTimer = null;

export function getState() {
  return currentState;
}

export async function initState() {
  if (!invoke) {
    try {
      const raw = localStorage.getItem(WEB_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        currentState = {
          ...DEFAULT_STATE,
          ...parsed,
          playlists: parsed?.playlists?.length ? parsed.playlists : DEFAULT_STATE.playlists,
        };
      }
    } catch (err) {
      console.warn("Could not read localStorage state:", err);
    }
    if (typeof recitersMod.normalizeLegacyReciterId === "function") {
      currentState.last_reciter_id = recitersMod.normalizeLegacyReciterId(currentState.last_reciter_id);
    }
    return currentState;
  }
  try {
    const loaded = await invoke("load_app_state");
    currentState = {
      ...DEFAULT_STATE,
      ...loaded,
      playlists: loaded?.playlists?.length ? loaded.playlists : DEFAULT_STATE.playlists,
    };
  } catch (err) {
    console.warn("Could not load persisted state, using defaults:", err);
  }
  if (typeof recitersMod.normalizeLegacyReciterId === "function") {
    currentState.last_reciter_id = recitersMod.normalizeLegacyReciterId(currentState.last_reciter_id);
  }
  return currentState;
}

export function updateState(patch, immediate = false) {
  currentState = { ...currentState, ...patch };
  if (!invoke) {
    try {
      localStorage.setItem(WEB_STORAGE_KEY, JSON.stringify(currentState));
    } catch {}
    return;
  }

  clearTimeout(saveTimer);
  const persist = () => {
    invoke("save_app_state", { state: currentState }).catch((err) => {
      console.warn("Failed to persist state:", err);
    });
  };

  if (immediate) {
    persist();
  } else {
    saveTimer = setTimeout(persist, 400);
  }
}

export function toggleFavoriteSurah(surahNumber) {
  const exists = currentState.favorites.includes(surahNumber);
  const favorites = exists
    ? currentState.favorites.filter((n) => n !== surahNumber)
    : [...currentState.favorites, surahNumber].sort((a, b) => a - b);
  updateState({ favorites }, true);
  return !exists;
}

export function toggleFavoriteReciter(reciterId) {
  const exists = currentState.favorite_reciters.includes(reciterId);
  const favorite_reciters = exists
    ? currentState.favorite_reciters.filter((id) => id !== reciterId)
    : [...currentState.favorite_reciters, reciterId];
  updateState({ favorite_reciters }, true);
  return !exists;
}

export function toggleBookmark(surahNumber, ayahNumber) {
  const key = `${surahNumber}:${ayahNumber}`;
  const exists = currentState.bookmarks.includes(key);
  const bookmarks = exists
    ? currentState.bookmarks.filter((b) => b !== key)
    : [key, ...currentState.bookmarks].slice(0, 40);
  updateState({ bookmarks }, true);
  return !exists;
}

export function createPlaylist(name) {
  const trimmed = name.trim();
  if (!trimmed) return null;
  const playlist = {
    id: `pl_${Date.now()}`,
    name: trimmed,
    surahs: [],
  };
  updateState({ playlists: [...currentState.playlists, playlist] }, true);
  return playlist;
}

export function deletePlaylist(playlistId) {
  updateState(
    { playlists: currentState.playlists.filter((p) => p.id !== playlistId) },
    true
  );
}

export function toggleSurahInPlaylist(playlistId, surahNumber) {
  let added = false;
  const playlists = currentState.playlists.map((p) => {
    if (p.id !== playlistId) return p;
    const exists = p.surahs.includes(surahNumber);
    added = !exists;
    return {
      ...p,
      surahs: exists ? p.surahs.filter((n) => n !== surahNumber) : [...p.surahs, surahNumber],
    };
  });
  updateState({ playlists }, true);
  return added;
}
