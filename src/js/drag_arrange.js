/**
 * Immediate Mouse & Touch Spatial Drag & Repositioning for Uns (أُنس).
 * Drag any button, icon, card, dock, nav rail, or capsule (>9px move or 240ms hold)
 * without selecting text or fighting clicks. Persists per element in `state.custom_positions`.
 */

import { sfx } from "./sfx.js";
import { getWebGLGlassEngine } from "./webgl_glass.js";

const DRAGGABLE_SELECTOR = [
  ".nav-ornament .ornament-btn",
  ".nav-ornament",
  ".capsule-action",
  "#zen-mode-btn",
  ".top-hud-capsule",
  ".mindful-tag-pill",
  ".home-hero-header",
  "#friday-kahf-banner",
  ".bio-coverflow-wrap",
  "#reader-panel",
  "#khatma-panel",
  "#hifz-panel",
  "#prayer-panel",
  ".dock-circle-btn",
  ".dock-gooey-orb-side",
  ".player-dock-pill",
  "#player-surah-btn",
  "#player-reciter-btn",
  "#reciter-style-trigger-btn",
  "#play-pause-btn",
  "#surah-art-badge",
  "#fullscreen-ayah-card",
  ".player-card",
].join(", ");

const HOLD_MS = 240;
const MOVE_START_PX = 9;

let getStateFn = null;
let updateStateFn = null;
let suppressNextClickUntil = 0;
let suppressNextClickEl = null;

function getStableDragId(el) {
  if (!el) return null;
  if (el.dataset.dragId) return el.dataset.dragId;
  if (el.id) return `#${el.id}`;
  if (el.classList.contains("nav-ornament")) return ".nav-ornament";
  if (el.classList.contains("top-hud-capsule")) return ".top-hud-capsule";
  if (el.classList.contains("mindful-tag-pill")) return ".mindful-tag-pill";
  if (el.classList.contains("home-hero-header")) return ".home-hero-header";
  if (el.classList.contains("bio-coverflow-wrap")) return ".bio-coverflow-wrap";
  if (el.classList.contains("player-card")) return ".player-card";
  return null;
}

function applyElementOffset(el, x, y) {
  if (!el) return;
  if (Math.abs(x) < 0.5 && Math.abs(y) < 0.5) {
    el.style.removeProperty("--drag-x");
    el.style.removeProperty("--drag-y");
    el.classList.remove("has-custom-pos");
  } else {
    el.style.setProperty("--drag-x", `${Math.round(x)}px`);
    el.style.setProperty("--drag-y", `${Math.round(y)}px`);
    el.classList.add("has-custom-pos");
  }
}

export function applyAllCustomPositions() {
  const positions = getStateFn?.()?.custom_positions || {};
  document.querySelectorAll(DRAGGABLE_SELECTOR).forEach((el) => {
    const key = getStableDragId(el);
    if (!key) return;
    const coords = positions[key];
    if (Array.isArray(coords) && coords.length === 2) {
      applyElementOffset(el, Number(coords[0]) || 0, Number(coords[1]) || 0);
    } else {
      applyElementOffset(el, 0, 0);
    }
  });
  const gl = getWebGLGlassEngine?.();
  gl?.invalidateLenses?.();
  gl?.bumpActivity?.(400);
}

export function resetAllCustomPositions() {
  updateStateFn?.({ custom_positions: {} }, true);
  applyAllCustomPositions();
  sfx.tap?.();
}

export function initDragArrange({ getState, updateState }) {
  getStateFn = getState;
  updateStateFn = updateState;
  applyAllCustomPositions();

  let holdTimer = null;
  let candidate = null;

  const cancelHold = () => {
    if (holdTimer) {
      clearTimeout(holdTimer);
      holdTimer = null;
    }
  };

  const activateDrag = () => {
    if (!candidate || candidate.active) return;
    cancelHold();
    candidate.active = true;
    candidate.el.classList.add("is-holding-drag");
    try {
      window.getSelection?.()?.removeAllRanges?.();
    } catch {}
    sfx.tap?.();
    getWebGLGlassEngine?.()?.bumpActivity?.(600);
  };

  // Prevent native browser ghost-dragging of images/icons
  document.addEventListener("dragstart", (e) => {
    if (e.target.closest?.(DRAGGABLE_SELECTOR) || e.target.tagName === "IMG") {
      e.preventDefault();
    }
  });

  document.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    // Preserve scrolling and text selection inside Quran/Tafsir text, sliders, inputs
    if (e.target.closest("input, select, textarea, .ayah-text, .tafsir-text, .hifz-ayah-preview")) return;
    const rawTarget = e.target.closest?.(DRAGGABLE_SELECTOR);
    if (!rawTarget) return;
    // Ignore drags starting on scrollbar gutters inside scrollable elements
    const scroller = e.target;
    if (
      scroller &&
      scroller.clientWidth > 0 &&
      scroller.scrollHeight > scroller.clientHeight &&
      (e.offsetX > scroller.clientWidth || e.offsetX < 0)
    ) {
      return;
    }
    // Allow normal vertical scroll inside scrollable panes unless grabbing their header or empty frame
    if (
      (rawTarget.matches?.("#reader-panel, #khatma-panel, #hifz-panel, #prayer-panel")) &&
      e.target.closest(".reader-scroll, .wird-list, .prayer-grid")
    ) {
      return;
    }
    const key = getStableDragId(rawTarget);
    if (!key) return;

    cancelHold();
    const startX = e.clientX;
    const startY = e.clientY;
    const saved = getStateFn?.()?.custom_positions?.[key];
    const baseX = Array.isArray(saved) ? Number(saved[0]) || 0 : 0;
    const baseY = Array.isArray(saved) ? Number(saved[1]) || 0 : 0;

    candidate = { el: rawTarget, key, startX, startY, baseX, baseY, curX: baseX, curY: baseY, active: false };
    holdTimer = setTimeout(activateDrag, HOLD_MS);
  });

  document.addEventListener(
    "pointermove",
    (e) => {
      if (!candidate) return;
      const dx = e.clientX - candidate.startX;
      const dy = e.clientY - candidate.startY;
      if (!candidate.active) {
        if (Math.hypot(dx, dy) >= MOVE_START_PX) {
          activateDrag();
        } else {
          return;
        }
      }
      candidate.curX = candidate.baseX + dx;
      candidate.curY = candidate.baseY + dy;
      applyElementOffset(candidate.el, candidate.curX, candidate.curY);
      const gl = getWebGLGlassEngine?.();
      gl?.invalidateLenses?.();
      gl?.bumpActivity?.(350);
    },
    { passive: true }
  );

  const finishDrag = () => {
    cancelHold();
    if (!candidate) return;
    if (candidate.active) {
      candidate.el.classList.remove("is-holding-drag");
      suppressNextClickEl = candidate.el;
      suppressNextClickUntil = performance.now() + 300;
      const prevMap = { ...(getStateFn?.()?.custom_positions || {}) };
      prevMap[candidate.key] = [Math.round(candidate.curX), Math.round(candidate.curY)];
      updateStateFn?.({ custom_positions: prevMap }, true);
      sfx.complete?.();
      const gl = getWebGLGlassEngine?.();
      gl?.invalidateLenses?.();
      gl?.bumpActivity?.(450);
    }
    candidate = null;
  };

  document.addEventListener("pointerup", finishDrag, { passive: true });
  document.addEventListener("pointercancel", finishDrag, { passive: true });

  // Prevent accidentally firing the dragged widget's click right after drag drop
  document.addEventListener(
    "click",
    (e) => {
      if (
        suppressNextClickEl &&
        performance.now() < suppressNextClickUntil &&
        (e.target === suppressNextClickEl || suppressNextClickEl.contains(e.target))
      ) {
        e.preventDefault();
        e.stopPropagation();
        suppressNextClickEl = null;
      }
    },
    true
  );

  // Alt + DoubleClick resets a dragged element back to its home spot
  document.addEventListener("dblclick", (e) => {
    if (!e.altKey) return;
    const target = e.target.closest?.(DRAGGABLE_SELECTOR);
    const key = getStableDragId(target);
    if (!key) return;
    const nextMap = { ...(getStateFn?.()?.custom_positions || {}) };
    if (key in nextMap) {
      delete nextMap[key];
      updateStateFn?.({ custom_positions: nextMap }, true);
      applyElementOffset(target, 0, 0);
      sfx.tap?.();
      getWebGLGlassEngine?.()?.invalidateLenses?.();
    }
  });
}
