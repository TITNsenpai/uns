/**
 * Android TV D-Pad Spatial Navigation & Remote Control Engine + Mobile Platform Adaptation
 */

export function detectPlatform() {
  const params = new URLSearchParams(window.location.search);
  const p = params.get("platform");
  const ua = navigator.userAgent || "";
  if (p === "tv" || window.__UNS_ANDROID_TV__ === true || /Android TV|AFT[A-Z]|BRAVIA|MIBOX|SHIELD|SmartTV|GoogleTV/i.test(ua)) {
    return "tv";
  }
  if (p === "android" || /Android/i.test(ua)) {
    return window.innerWidth >= 700 ? "tablet" : "mobile";
  }
  if (window.innerWidth <= 640) return "mobile";
  if (window.innerWidth <= 1100) return "tablet";
  return "desktop";
}

function getFocusableElements() {
  const selectors = [
    "button:not([disabled]):not(.hidden)",
    "input:not([disabled])",
    "select:not([disabled])",
    "[tabindex='0']",
  ].join(",");
  return Array.from(document.querySelectorAll(selectors)).filter((el) => {
    if (el.offsetParent === null) return false;
    const style = window.getComputedStyle(el);
    if (style.visibility === "hidden" || style.display === "none") return false;
    const r = el.getBoundingClientRect();
    return r.width > 8 && r.height > 8;
  });
}

function moveSpatialFocus(dir) {
  const items = getFocusableElements();
  if (items.length === 0) return;
  const active = document.activeElement;
  if (!active || !items.includes(active)) {
    const firstPreferred = document.getElementById("tv-play-toggle-btn") || items[0];
    firstPreferred?.focus({ preventScroll: false });
    return;
  }
  const src = active.getBoundingClientRect();
  const sx = src.left + src.width / 2;
  const sy = src.top + src.height / 2;

  let best = null;
  let bestScore = Infinity;

  for (const el of items) {
    if (el === active) continue;
    const r = el.getBoundingClientRect();
    const tx = r.left + r.width / 2;
    const ty = r.top + r.height / 2;
    const dx = tx - sx;
    const dy = ty - sy;

    let valid = false;
    let primary = 0;
    let cross = 0;
    if (dir === "left" && dx < -6) { valid = true; primary = -dx; cross = Math.abs(dy); }
    if (dir === "right" && dx > 6) { valid = true; primary = dx; cross = Math.abs(dy); }
    if (dir === "up" && dy < -6) { valid = true; primary = -dy; cross = Math.abs(dx); }
    if (dir === "down" && dy > 6) { valid = true; primary = dy; cross = Math.abs(dx); }
    if (!valid) continue;

    const score = primary + cross * 2.2;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }

  if (best) {
    best.focus({ preventScroll: false });
    best.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }
}

export function initTvAndMobileSupport(actions = {}) {
  const platform = detectPlatform();
  document.documentElement.dataset.platform = platform;

  window.addEventListener("resize", () => {
    const next = detectPlatform();
    if (document.documentElement.dataset.platform !== "tv") {
      document.documentElement.dataset.platform = next;
    }
  });

  // Wire mobile bottom navigation bar
  document.querySelectorAll("[data-mob-view]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const v = btn.dataset.mobView;
      if (v === "sidebar") actions.toggleSidebar?.();
      else if (v === "help") actions.openHelp?.();
      else actions.switchView?.(v);
    });
  });

  // Wire TV Quick Launch Bar
  document.getElementById("tv-play-toggle-btn")?.addEventListener("click", () => actions.togglePlayPause?.());
  document.getElementById("tv-radio-btn")?.addEventListener("click", () => actions.toggleRadio?.());
  document.getElementById("tv-mushaf3d-btn")?.addEventListener("click", () => actions.switchView?.("mushaf3d"));
  document.getElementById("tv-prev-surah-btn")?.addEventListener("click", () => actions.stepSurah?.(-1));
  document.getElementById("tv-next-surah-btn")?.addEventListener("click", () => actions.stepSurah?.(1));
  document.getElementById("tv-zen-btn")?.addEventListener("click", () => actions.toggleZen?.());
  document.getElementById("tv-help-btn")?.addEventListener("click", () => actions.openHelp?.());

  const handleRemoteKey = (key) => {
    const isTv = document.documentElement.dataset.platform === "tv";
    if (!isTv) return false;
    if (key === "ArrowLeft") { moveSpatialFocus("left"); return true; }
    if (key === "ArrowRight") { moveSpatialFocus("right"); return true; }
    if (key === "ArrowUp") { moveSpatialFocus("up"); return true; }
    if (key === "ArrowDown") { moveSpatialFocus("down"); return true; }
    if (key === "Enter" || key === "Select" || key === "NumpadEnter") {
      const active = document.activeElement;
      if (active && active !== document.body) {
        active.click();
        return true;
      }
    }
    if (key === "Escape" || key === "Backspace" || key === "GoBack") {
      actions.handleBack?.();
      return true;
    }
    if (key === "MediaPlayPause") { actions.togglePlayPause?.(); return true; }
    if (key === "MediaTrackNext" || key === "ChannelUp") { actions.stepSurah?.(1); return true; }
    if (key === "MediaTrackPrevious" || key === "ChannelDown") { actions.stepSurah?.(-1); return true; }
    return false;
  };

  window.addEventListener("keydown", (e) => {
    if (handleRemoteKey(e.key)) {
      e.preventDefault();
    }
  });

  // Hardware remote hook callable from Android WebView MainActivity
  window.__unsAndroidKey = (keyName) => {
    if (keyName === "BACK") {
      return actions.handleBack?.() || false;
    }
    if (keyName === "MEDIA_PLAY_PAUSE") { actions.togglePlayPause?.(); return true; }
    if (keyName === "MEDIA_NEXT") { actions.stepSurah?.(1); return true; }
    if (keyName === "MEDIA_PREV") { actions.stepSurah?.(-1); return true; }
    return handleRemoteKey(keyName);
  };

  if (platform === "tv") {
    setTimeout(() => {
      const first = document.getElementById("tv-play-toggle-btn") || document.getElementById("play-pause-btn");
      first?.focus();
    }, 350);
  }
}
