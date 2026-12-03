/**
 * Uns Dynamic Island (Nusa-inspired top-edge living notch in Liquid Glass style).
 * Communicates with main window over Tauri events AND BroadcastChannel fallback.
 */

const tauriCore = window.__TAURI__?.core;
const tauriEvent = window.__TAURI__?.event;
const bc = typeof BroadcastChannel !== "undefined" ? new BroadcastChannel("uns_notch_channel") : null;
import { sfx } from "./sfx.js";

sfx.setQuietCheck(() => isPlayingState);

const COLLAPSED_W = 274;
const COLLAPSED_H = 40;
const MINIMAL_W = 148;
const MINIMAL_H = 28;
const TUCKED_W = 114;
const TUCKED_H = 16;
const EXPANDED_W = 464;
const EXPANDED_H = 298;

const shell = document.getElementById("notch-shell");
const miniAvatar = document.getElementById("notch-mini-avatar");
const brandBadge = document.getElementById("notch-brand-badge");
const miniTitle = document.getElementById("notch-mini-title");
const miniBadge = document.getElementById("notch-mini-badge");
const miniEq = document.getElementById("notch-mini-eq");

const headerSurah = document.getElementById("notch-header-surah");
const headerAyah = document.getElementById("notch-header-ayah");
const pinBtn = document.getElementById("notch-pin-btn");
const openAppBtn = document.getElementById("notch-open-app-btn");

const expAvatar = document.getElementById("notch-exp-avatar");
const expReciter = document.getElementById("notch-exp-reciter");
const expStyle = document.getElementById("notch-exp-style");
const ayahBox = document.getElementById("notch-ayah-box");
const ayahTextEl = document.getElementById("notch-ayah-text");
const seekSlider = document.getElementById("notch-seek-slider");
const timeCurEl = document.getElementById("notch-time-cur");
const timeRemEl = document.getElementById("notch-time-rem");

const playBtn = document.getElementById("notch-play-btn");
const playIcon = document.getElementById("notch-play-icon");
const pauseIcon = document.getElementById("notch-pause-icon");
const prevSurahBtn = document.getElementById("notch-prev-surah-btn");
const nextSurahBtn = document.getElementById("notch-next-surah-btn");
const seekBackBtn = document.getElementById("notch-seek-back-btn");
const seekFwdBtn = document.getElementById("notch-seek-fwd-btn");

const prayerCityEl = document.getElementById("notch-prayer-city");
const prayerNextNameEl = document.getElementById("notch-prayer-next-name");
const prayerNextTimeEl = document.getElementById("notch-prayer-next-time");
const prayerDeltaEl = document.getElementById("notch-prayer-delta");
const prayerGridEl = document.getElementById("notch-prayer-grid");

const ambMuteBtn = document.getElementById("notch-amb-mute-btn");
const radioBtn = document.getElementById("notch-radio-btn");
const zenBtn = document.getElementById("notch-zen-btn");
const focusMainBtn = document.getElementById("notch-focus-main-btn");

let isExpanded = false;
let isPinned = false;
let isPlayingState = false;
let autohideEnabled = true;
let collapseTimer = null;
let shrinkWindowTimer = null;
let idleMinimalTimer = null;
let idleTuckTimer = null;
let ignoreLeaveUntil = 0;
let activePage = 0;
let lastRenderedAyahKey = "";

function updateCollapsedRegion() {
  if (isExpanded || !tauriCore?.invoke) return;
  let w = COLLAPSED_W;
  let h = COLLAPSED_H;
  if (shell.classList.contains("is-tucked")) {
    w = TUCKED_W;
    h = TUCKED_H;
  } else if (shell.classList.contains("is-minimal")) {
    w = MINIMAL_W;
    h = MINIMAL_H;
  }
  tauriCore.invoke("set_notch_bounds", { expanded: false, width: w, height: h }).catch(() => {});
}

function scheduleIdleShrink() {
  clearTimeout(idleMinimalTimer);
  clearTimeout(idleTuckTimer);
  if (!autohideEnabled || isExpanded || isPinned) {
    shell.classList.remove("is-minimal", "is-tucked");
    updateCollapsedRegion();
    return;
  }
  idleMinimalTimer = setTimeout(() => {
    if (autohideEnabled && !isExpanded && !isPinned) {
      shell.classList.add("is-minimal");
      shell.classList.remove("is-tucked");
      setTimeout(updateCollapsedRegion, 240);
    }
  }, isPlayingState ? 4200 : 2200);
  idleTuckTimer = setTimeout(() => {
    if (autohideEnabled && !isExpanded && !isPinned) {
      shell.classList.add("is-minimal", "is-tucked");
      setTimeout(updateCollapsedRegion, 260);
    }
  }, isPlayingState ? 6200 : 3800);
}

const AR_DIGITS = "٠١٢٣٤٥٦٧٨٩";
function toArDigits(val) {
  return String(val).replace(/\d/g, (d) => AR_DIGITS[Number(d)]);
}

function formatClockSecs(secs) {
  const s = Math.max(0, Math.floor(Number(secs) || 0));
  const mins = Math.floor(s / 60);
  const rem = s % 60;
  return `${toArDigits(mins)}:${toArDigits(String(rem).padStart(2, "0"))}`;
}

function formatNowClock() {
  const now = new Date();
  let h = now.getHours();
  const suffix = h >= 12 ? "م" : "ص";
  h = h % 12 || 12;
  const m = String(now.getMinutes()).padStart(2, "0");
  return `${toArDigits(h)}:${toArDigits(m)} ${suffix}`;
}

function sendAction(action, payload = {}) {
  const msg = { action, ...payload };
  tauriEvent?.emit?.("uns:notch-action", msg).catch(() => {});
  bc?.postMessage(msg);
}

async function setExpanded(nextExpanded) {
  clearTimeout(collapseTimer);
  clearTimeout(shrinkWindowTimer);
  clearTimeout(idleMinimalTimer);
  clearTimeout(idleTuckTimer);
  if (nextExpanded === isExpanded) return;
  isExpanded = nextExpanded;
  if (nextExpanded) sfx.open();
  else sfx.close();

  if (nextExpanded) {
    ignoreLeaveUntil = performance.now() + 380;
    shell.classList.remove("is-minimal", "is-tucked");
    if (tauriCore?.invoke) {
      await tauriCore.invoke("set_notch_bounds", {
        expanded: true,
        width: EXPANDED_W + 16,
        height: EXPANDED_H + 14,
      }).catch(() => {});
    }
    shell.classList.add("is-expanded");
    document.getElementById("notch-expanded")?.setAttribute("aria-hidden", "false");
  } else {
    shell.classList.remove("is-expanded");
    document.getElementById("notch-expanded")?.setAttribute("aria-hidden", "true");
    shrinkWindowTimer = setTimeout(() => {
      if (!isExpanded) {
        updateCollapsedRegion();
        scheduleIdleShrink();
      }
    }, 300);
  }
}

function switchPage(pageIdx) {
  activePage = ((pageIdx % 3) + 3) % 3;
  document.querySelectorAll(".notch-page").forEach((el) => {
    el.classList.toggle("is-active", Number(el.dataset.page) === activePage);
  });
  document.querySelectorAll(".notch-page-dot").forEach((dot) => {
    dot.classList.toggle("is-active", Number(dot.dataset.gotoPage) === activePage);
  });
}

function renderSyncedAyah(state) {
  const surahNum = state.surahNum || 1;
  const ayahNum = state.ayahNum ?? 1;
  const wordNum = state.activeWordIndex ?? null;
  const key = `${surahNum}:${ayahNum}:${wordNum ?? ""}`;
  if (key === lastRenderedAyahKey) return;
  lastRenderedAyahKey = key;

  if (ayahNum === 0) {
    ayahTextEl.textContent = state.ayahText || "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";
    return;
  }

  const tokens = Array.isArray(state.ayahTokens) ? state.ayahTokens : [];
  if (tokens.length === 0) {
    ayahTextEl.textContent = state.ayahText || "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ ﴿١﴾";
    return;
  }

  const frag = document.createDocumentFragment();
  tokens.forEach((tok, idx) => {
    const span = document.createElement("span");
    if (tok.wordIndex !== null && tok.wordIndex !== undefined) {
      span.className = `ayah-word${tok.wordIndex === wordNum ? " is-active-word" : ""}`;
    }
    span.textContent = idx < tokens.length - 1 ? `${tok.text} ` : tok.text;
    frag.appendChild(span);
  });
  const marker = document.createElement("span");
  marker.className = "ayah-marker";
  marker.textContent = ` ﴿${toArDigits(ayahNum)}﴾`;
  frag.appendChild(marker);
  ayahTextEl.replaceChildren(frag);
}

function applySyncState(state) {
  if (!state) return;
  if (typeof state.sfx_enabled === "boolean") {
    sfx.setEnabled(state.sfx_enabled);
  }
  if (typeof state.sfx_volume === "number") {
    sfx.setVolume(state.sfx_volume);
  }
  if (typeof state.notch_autohide === "boolean") {
    autohideEnabled = state.notch_autohide;
  }
  const playing = Boolean(state.playing);
  const playChanged = playing !== isPlayingState;
  isPlayingState = playing;
  shell.classList.toggle("is-playing", playing);
  if (playChanged && !isExpanded && !isPinned) {
    // Briefly surface the pill when play state changes, then gracefully tuck back into top droplet
    shell.classList.remove("is-minimal", "is-tucked");
    updateCollapsedRegion();
    scheduleIdleShrink();
  } else if (!autohideEnabled && (shell.classList.contains("is-tucked") || shell.classList.contains("is-minimal"))) {
    shell.classList.remove("is-minimal", "is-tucked");
    updateCollapsedRegion();
  }
  playIcon.classList.toggle("hidden", playing);
  pauseIcon.classList.toggle("hidden", !playing);
  miniEq.classList.toggle("hidden", !playing);

  if (state.reciterPhoto) {
    miniAvatar.src = state.reciterPhoto;
    miniAvatar.classList.remove("hidden");
    brandBadge.classList.add("hidden");
    expAvatar.src = state.reciterPhoto;
  } else {
    miniAvatar.classList.add("hidden");
    brandBadge.classList.remove("hidden");
  }

  const surahTitle = state.radioActive ? "إذاعة القاهرة" : state.surahName || "سُورَةُ الفَاتِحَةِ";
  miniTitle.textContent = playing ? surahTitle : "أُنس • تلاوة وتدبر";
  miniBadge.textContent = playing
    ? state.nextPrayerShort || formatClockSecs(state.currentSecs)
    : state.nextPrayerShort || formatNowClock();

  headerSurah.textContent = surahTitle;
  headerAyah.textContent = state.radioActive
    ? "بث مباشر"
    : state.ayahNum === 0
      ? "البسملة"
      : `آية ${toArDigits(state.ayahNum || 1)}`;
  expReciter.textContent = state.reciterName || "محمود خليل الحصري";
  expStyle.textContent = state.readingLabel || "المصحف المرتل • حفص عن عاصم";

  renderSyncedAyah(state);

  const cur = Number(state.currentSecs || 0);
  const dur = Number(state.durationSecs || 0);
  timeCurEl.textContent = formatClockSecs(cur);
  timeRemEl.textContent = dur > 0 ? `-${formatClockSecs(Math.max(0, dur - cur))}` : "-٠:٠٠";
  if (dur > 0 && document.activeElement !== seekSlider) {
    seekSlider.value = String(((cur / dur) * 100).toFixed(1));
  }

  // Prayer Page
  if (state.cityLabel) prayerCityEl.textContent = state.cityLabel;
  if (state.nextPrayerName) prayerNextNameEl.textContent = state.nextPrayerName;
  if (state.nextPrayerTime) prayerNextTimeEl.textContent = state.nextPrayerTime;
  if (state.nextPrayerDelta) prayerDeltaEl.textContent = state.nextPrayerDelta;
  if (Array.isArray(state.prayers) && state.prayers.length > 0) {
    const pFrag = document.createDocumentFragment();
    for (const p of state.prayers) {
      const cell = document.createElement("div");
      cell.className = `notch-prayer-cell${p.isNext ? " is-next" : ""}`;
      cell.innerHTML = `<span class="notch-prayer-cell-name">${p.name}</span><span class="notch-prayer-cell-time">${p.time}</span>`;
      pFrag.appendChild(cell);
    }
    prayerGridEl.replaceChildren(pFrag);
  }

  // Ambient Chips
  const activeAmb = new Set(Array.isArray(state.activeAmbientIds) ? state.activeAmbientIds : []);
  document.querySelectorAll(".notch-amb-chip").forEach((btn) => {
    btn.classList.toggle("is-active", activeAmb.has(btn.dataset.ambId));
  });
  radioBtn?.classList.toggle("notch-pill-btn--cta", Boolean(state.radioActive));
}

// Hover / Leave spring behavior with generous top-edge droplet trigger zone
document.querySelector(".notch-root")?.addEventListener("mouseenter", () => {
  setExpanded(true);
});

shell.addEventListener("mouseenter", () => {
  setExpanded(true);
});

scheduleIdleShrink();

shell.addEventListener("mouseleave", () => {
  if (isPinned || performance.now() < ignoreLeaveUntil) return;
  clearTimeout(collapseTimer);
  collapseTimer = setTimeout(() => {
    setExpanded(false);
  }, 240);
});

shell.addEventListener("click", (e) => {
  if (!isExpanded && !e.target.closest("button")) {
    setExpanded(true);
  }
});

// Wheel horizontally/vertically on expanded notch footer/pages to switch pages
shell.addEventListener(
  "wheel",
  (e) => {
    if (!isExpanded || Math.abs(e.deltaX) + Math.abs(e.deltaY) < 10) return;
    if (e.target.closest(".notch-ayah-box")) return;
    e.preventDefault();
    switchPage(activePage + (e.deltaY + e.deltaX > 0 ? 1 : -1));
  },
  { passive: false }
);

document.querySelectorAll(".notch-page-dot").forEach((dot) => {
  dot.addEventListener("click", (e) => {
    e.stopPropagation();
    switchPage(Number(dot.dataset.gotoPage));
  });
});

pinBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  isPinned = !isPinned;
  pinBtn.classList.toggle("is-pinned", isPinned);
  pinBtn.setAttribute("aria-pressed", isPinned ? "true" : "false");
});

openAppBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  sendAction("focus-main");
});
focusMainBtn.addEventListener("click", () => sendAction("focus-main"));
ayahBox.addEventListener("click", () => sendAction("focus-reader"));
playBtn.addEventListener("click", () => sendAction("toggle-play"));
prevSurahBtn.addEventListener("click", () => sendAction("prev-surah"));
nextSurahBtn.addEventListener("click", () => sendAction("next-surah"));
seekBackBtn.addEventListener("click", () => sendAction("seek-by", { delta: -10 }));
seekFwdBtn.addEventListener("click", () => sendAction("seek-by", { delta: 10 }));
seekSlider.addEventListener("input", () => {
  sendAction("seek-pct", { pct: Number(seekSlider.value) });
});
ambMuteBtn.addEventListener("click", () => sendAction("mute-ambient"));
radioBtn.addEventListener("click", () => sendAction("toggle-radio"));
zenBtn.addEventListener("click", () => sendAction("toggle-zen"));

document.querySelectorAll(".notch-amb-chip").forEach((btn) => {
  btn.addEventListener("click", () => {
    sendAction("toggle-ambient", { id: btn.dataset.ambId });
  });
});

document.addEventListener("click", (e) => {
  if (e.target.closest("button, .notch-page-dot")) {
    sfx.tap();
  }
});

// Clock refresh when idle
setInterval(() => {
  if (!shell.classList.contains("is-playing") && !miniBadge.dataset.hasPrayer) {
    miniBadge.textContent = formatNowClock();
  }
}, 15000);

// Listen for main app sync events
tauriEvent?.listen?.("uns:notch-sync", (ev) => {
  applySyncState(ev.payload);
});
if (bc) {
  bc.onmessage = (ev) => {
    if (ev.data?.type === "sync") {
      applySyncState(ev.data.payload);
    }
  };
}

// Ask main window for initial state on startup
setTimeout(() => sendAction("request-sync"), 180);
