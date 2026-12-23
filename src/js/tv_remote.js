/**
 * Deterministic Device-Class Detection (Phone / Tablet / Desktop / TV),
 * Android TV D-Pad Spatial Navigation Engine (RTL-aware shelves & modal focus trap),
 * and Mobile / Hardware Remote Bridge.
 */

const TV_UA_RE = /Android TV|BRAVIA|AFT[A-Z]|MIBOX|GoogleTV|SHIELD|SmartTV|Leanback/i;

export function getLockedAppTarget() {
  if (typeof window === "undefined") return null;
  const raw = window.__UNS_TARGET__ || document.documentElement.dataset.appTarget || null;
  if (raw === "mobile" || raw === "tablet" || raw === "tv" || raw === "linux" || raw === "windows") {
    return raw;
  }
  return null;
}

export function detectDeviceClass() {
  if (typeof window === "undefined") return "desktop";

  // 1) Explicit standalone build target ALWAYS wins — zero runtime misclassification!
  const locked = getLockedAppTarget();
  if (locked === "mobile") return "phone";
  if (locked === "tablet") return "tablet";
  if (locked === "tv") return "tv";
  if (locked === "linux" || locked === "windows") return "desktop";

  // 2) Web / GitHub Pages fallback (never classify coarse tablets as TV!)
  const params = new URLSearchParams(window.location.search);
  const p = params.get("platform");
  if (p === "mobile" || p === "phone") return "phone";
  if (p === "tablet") return "tablet";
  if (p === "tv") return "tv";
  if (p === "linux" || p === "windows" || p === "desktop") return "desktop";

  const ua = navigator.userAgent || "";
  const coarse = Boolean(window.matchMedia?.("(pointer: coarse)")?.matches);
  const isTv =
    window.__UNS_ANDROID_TV__ === true ||
    document.documentElement.dataset.platform === "tv" ||
    TV_UA_RE.test(ua);

  if (isTv) return "tv";
  // Keep rotated landscape phones (short height + coarse touch) in phone mode!
  if (window.innerWidth <= 600 || (coarse && window.innerHeight <= 540 && window.innerWidth <= 960)) {
    return "phone";
  }
  if (coarse || (window.innerWidth > 600 && window.innerWidth < 1200)) return "tablet";
  return "desktop";
}

export function detectPlatform() {
  const locked = getLockedAppTarget();
  if (locked) return locked;
  const dc = detectDeviceClass();
  return dc === "phone" ? "mobile" : dc;
}

const MODAL_IDS_TOP_TO_BOTTOM = [
  "ambient-lock-screen",
  "tafsir-modal",
  "playlist-modal",
  "help-modal",
  "settings-modal",
  "reciter-modal",
  "m3d-jump-sheet",
  "phone-more-sheet",
  "phone-now-playing-sheet",
];

function getActiveModalScope() {
  for (const id of MODAL_IDS_TOP_TO_BOTTOM) {
    const el = document.getElementById(id);
    if (el && !el.classList.contains("hidden")) {
      return el;
    }
  }
  const openPopover = document.querySelector(".dock-popover:not(.hidden)");
  if (openPopover) return openPopover;
  return null;
}

function getFocusableElements(rootEl = null) {
  const scope = rootEl || getActiveModalScope() || document;
  const selectors = [
    "button:not([disabled]):not(.hidden)",
    "input:not([disabled]):not(.hidden)",
    "select:not([disabled]):not(.hidden)",
    "[role='button']:not([disabled]):not(.hidden)",
    "[tabindex='0']:not(.hidden)",
  ].join(",");

  return Array.from(scope.querySelectorAll(selectors)).filter((el) => {
    if (el.closest(".hidden")) return false;
    if (el.offsetParent === null && window.getComputedStyle(el).position !== "fixed") return false;
    const style = window.getComputedStyle(el);
    if (style.visibility === "hidden" || style.display === "none" || style.pointerEvents === "none") {
      return false;
    }
    const r = el.getBoundingClientRect();
    return r.width > 8 && r.height > 8;
  });
}

function isSameShelfRow(srcEl, dstEl, srcRect, dstRect) {
  const srcShelf = srcEl.closest(".tv-shelf-row, .tv-np-transport-row, .tv-np-stepped-row, .nav-ornament, .tv-quick-bar, .tv-hero-ctas");
  const dstShelf = dstEl.closest(".tv-shelf-row, .tv-np-transport-row, .tv-np-stepped-row, .nav-ornament, .tv-quick-bar, .tv-hero-ctas");
  if (srcShelf && dstShelf && srcShelf === dstShelf) return true;
  const sy = srcRect.top + srcRect.height / 2;
  const ty = dstRect.top + dstRect.height / 2;
  return Math.abs(ty - sy) < 42;
}

function moveSpatialFocus(dir) {
  const items = getFocusableElements();
  if (items.length === 0) return;
  const active = document.activeElement;
  if (!active || !items.includes(active)) {
    const scope = getActiveModalScope();
    const firstPreferred = scope
      ? items[0]
      : document.getElementById("tv-hero-play-btn") ||
        document.getElementById("tv-play-toggle-btn") ||
        document.getElementById("mode-home-btn") ||
        items[0];
    firstPreferred?.focus({ preventScroll: false });
    firstPreferred?.scrollIntoView?.({ block: "nearest", inline: "center", behavior: "smooth" });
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
    if (dir === "left" && dx < -6) {
      valid = true;
      primary = -dx;
      cross = Math.abs(dy);
    } else if (dir === "right" && dx > 6) {
      valid = true;
      primary = dx;
      cross = Math.abs(dy);
    } else if (dir === "up" && dy < -6) {
      valid = true;
      primary = -dy;
      cross = Math.abs(dx);
    } else if (dir === "down" && dy > 6) {
      valid = true;
      primary = dy;
      cross = Math.abs(dx);
    }
    if (!valid) continue;

    let penalty = 0;
    const isHoriz = dir === "left" || dir === "right";
    if (isHoriz) {
      const sameRow = isSameShelfRow(active, el, src, r);
      penalty = sameRow ? cross * 1.4 : cross * 4.5 + 480;
    } else {
      penalty = cross * 2.2;
    }

    const score = primary + penalty;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }

  if (best) {
    best.focus({ preventScroll: false });
    best.scrollIntoView?.({ block: "nearest", inline: "center", behavior: "smooth" });
  }
}

export function focusFirstInTvScope() {
  if (document.documentElement.dataset.deviceClass !== "tv") return;
  const items = getFocusableElements();
  if (items.length === 0) return;
  const scope = getActiveModalScope();
  const target = scope
    ? items[0]
    : document.getElementById("tv-hero-play-btn") ||
      document.getElementById("tv-np-play-btn") ||
      items[0];
  target?.focus?.({ preventScroll: false });
}

export function initTvAndMobileSupport(actions = {}) {
  let resizeRaf = 0;

  const applyDeviceClass = () => {
    const deviceClass = detectDeviceClass();
    const locked = getLockedAppTarget();
    const prev = document.documentElement.dataset.deviceClass;
    document.documentElement.dataset.deviceClass = deviceClass;
    document.documentElement.dataset.platform =
      locked === "linux" || locked === "windows"
        ? locked
        : deviceClass === "phone"
          ? "mobile"
          : deviceClass;
    if (locked === "linux") {
      document.documentElement.dataset.os = "linux";
    }
    if (prev !== deviceClass) {
      actions.onDeviceClassChange?.(deviceClass, prev);
    }
    return deviceClass;
  };

  const initialClass = applyDeviceClass();
  window.__unsRefreshDeviceClass = applyDeviceClass;

  window.addEventListener("resize", () => {
    if (resizeRaf) return;
    resizeRaf = requestAnimationFrame(() => {
      resizeRaf = 0;
      applyDeviceClass();
    });
  });

  // Wire Phone 5-tab bottom navigation bar
  document.querySelectorAll("[data-mob-view]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const v = btn.dataset.mobView;
      if (v === "sidebar") actions.toggleSidebar?.();
      else if (v === "more") actions.openMoreSheet?.();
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
    const isTv = document.documentElement.dataset.deviceClass === "tv";
    if (!isTv) return false;
    const tag = document.activeElement?.tagName;

    if (key === "ArrowLeft") {
      moveSpatialFocus("left");
      return true;
    }
    if (key === "ArrowRight") {
      moveSpatialFocus("right");
      return true;
    }
    if (key === "ArrowUp") {
      moveSpatialFocus("up");
      return true;
    }
    if (key === "ArrowDown") {
      moveSpatialFocus("down");
      return true;
    }
    if (key === "Enter" || key === "Select" || key === "NumpadEnter") {
      const active = document.activeElement;
      if (active && active !== document.body) {
        if (active.tagName === "SELECT") {
          const nextIdx = (active.selectedIndex + 1) % Math.max(1, active.options.length);
          active.selectedIndex = nextIdx;
          active.dispatchEvent(new Event("change", { bubbles: true }));
          return true;
        }
        active.click();
        return true;
      }
    }
    if (key === "Escape" || key === "Backspace" || key === "GoBack") {
      if ((tag === "INPUT" || tag === "TEXTAREA") && key === "Backspace") {
        return false;
      }
      return Boolean(actions.handleBack?.());
    }
    if (key === "MediaPlayPause" || key === "MEDIA_PLAY_PAUSE") {
      actions.togglePlayPause?.();
      return true;
    }
    if (key === "MediaTrackNext" || key === "ChannelUp" || key === "MEDIA_NEXT") {
      actions.stepSurah?.(1);
      return true;
    }
    if (key === "MediaTrackPrevious" || key === "ChannelDown" || key === "MEDIA_PREV") {
      actions.stepSurah?.(-1);
      return true;
    }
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
      return Boolean(actions.handleBack?.());
    }
    if (keyName === "MEDIA_PLAY_PAUSE") {
      actions.togglePlayPause?.();
      return true;
    }
    if (keyName === "MEDIA_NEXT") {
      actions.stepSurah?.(1);
      return true;
    }
    if (keyName === "MEDIA_PREV") {
      actions.stepSurah?.(-1);
      return true;
    }
    return handleRemoteKey(keyName);
  };

  if (initialClass === "tv") {
    setTimeout(() => {
      focusFirstInTvScope();
    }, 320);
  }
}
