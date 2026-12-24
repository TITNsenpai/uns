/**
 * Under-Damped Harmonic Spring & Viscous Jelly Physics Engine
 * Inspired by real-time WebGL2 optical Liquid Glass interaction studies:
 * - Wide proximity cursor awareness (elements lean & pull smoothly as pointer approaches)
 * - True velocity spring integrator (stiffness + damping for organic overshoot & settle)
 * - Viscous scale-x / scale-y jelly elasticity + internal child parallax (--px, --py)
 */

import { getWebGLGlassEngine } from "./webgl_glass.js";

const BASE_INTERACTIVE_SELECTOR =
  ".nav-ornament, .ornament-btn, .dock-circle-btn, .ambient-card, .topbar-capsule, .player-card, .glass-pill, .play-btn-main, .surah-art-badge, .wird-card";
const SIDEBAR_ITEM_SELECTOR = ".sidebar-panel .surah-item";

const FLOAT_SELECTOR = ".mindful-tag-pill";

const states = new Map();
let pointer = { x: window.innerWidth * 0.5, y: window.innerHeight * 0.5, active: false };
let pointerDirty = false;
let rafId = null;
let lastInteractionAt = performance.now();

function getOrCreateState(el, indexHint = 0) {
  let s = states.get(el);
  if (!s) {
    s = {
      rx: 0,
      ry: 0,
      tx: 0,
      ty: 0,
      sx: 1,
      sy: 1,
      px: 0,
      py: 0,
      vrx: 0,
      vry: 0,
      vtx: 0,
      vty: 0,
      vsx: 0,
      vsy: 0,
      trx: 0,
      try: 0,
      ttx: 0,
      tty: 0,
      tsx: 1,
      tsy: 1,
      tpx: 0,
      tpy: 0,
      phase: (indexHint * 1.13) % (Math.PI * 2),
      floats: el.matches(FLOAT_SELECTOR),
    };
    states.set(el, s);
  }
  return s;
}

function stepSpring(val, vel, target, stiffness, damping) {
  const force = (target - val) * stiffness;
  const nextVel = (vel + force) * damping;
  return [val + nextVel, nextVel];
}

function updatePointerTargets() {
  pointerDirty = false;
  const shell = document.getElementById("app-shell");
  const drawerOpen = shell?.classList.contains("drawer-open");
  const popoverOpen = shell?.classList.contains("has-dock-popover");
  const selector = drawerOpen
    ? `${BASE_INTERACTIVE_SELECTOR}, ${SIDEBAR_ITEM_SELECTOR}`
    : BASE_INTERACTIVE_SELECTOR;
  const nodes = document.querySelectorAll(selector);
  nodes.forEach((el, idx) => {
    if (popoverOpen && el.classList.contains("player-card")) {
      const sPop = getOrCreateState(el, idx);
      sPop.trx = 0; sPop.try = 0; sPop.ttx = 0; sPop.tty = 0; sPop.tsx = 1; sPop.tsy = 1; sPop.tpx = 0; sPop.tpy = 0;
      return;
    }
    if (el.offsetWidth <= 0 || el.offsetHeight <= 0) return;
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const cx = rect.left + rect.width * 0.5;
    const cy = rect.top + rect.height * 0.5;
    const dx = pointer.x - cx;
    const dy = pointer.y - cy;
    const dist = Math.hypot(dx, dy);

    const maxRadius = Math.max(rect.width, rect.height) * 0.5 + 145;
    const insideBox =
      pointer.x >= rect.left - 14 &&
      pointer.x <= rect.right + 14 &&
      pointer.y >= rect.top - 14 &&
      pointer.y <= rect.bottom + 14;

    const s = getOrCreateState(el, idx);

    if (dist < maxRadius) {
      const proximity = Math.pow(1 - dist / maxRadius, 1.35);
      const nx = Math.max(-1, Math.min(1, dx / Math.max(rect.width * 0.55, 65)));
      const ny = Math.max(-1, Math.min(1, dy / Math.max(rect.height * 0.55, 50)));
      const isIcon = rect.width < 68;
      const isRail = el.classList.contains("nav-ornament");
      const isRailBtn = el.classList.contains("ornament-btn");
      const isLarge = rect.width > 540;

      const tiltAmp = isRail ? 2.6 : isRailBtn ? 6.0 : isLarge ? 1.8 : isIcon ? 10.5 : 7.2;
      const pullAmp = isRail ? 3.5 : isRailBtn ? 4.2 : isLarge ? 3.5 : isIcon ? 8.5 : 9.0;

      const activeBoost = insideBox ? 1.0 : proximity * 0.72;
      s.trx = -ny * tiltAmp * activeBoost;
      s.try = nx * tiltAmp * activeBoost;
      s.ttx = nx * pullAmp * activeBoost;
      s.tty = ny * pullAmp * activeBoost;

      const stretch = insideBox ? (isLarge ? 0.005 : 0.038) : proximity * 0.014;
      const axisBias = (Math.abs(nx) - Math.abs(ny)) * 0.018 * (insideBox ? 1 : 0.4);
      s.tsx = 1 + stretch + (isLarge ? 0 : axisBias);
      s.tsy = 1 + stretch - (isLarge ? 0 : axisBias);

      s.tpx = nx * (isLarge ? 2.0 : 5.5) * activeBoost;
      s.tpy = ny * (isLarge ? 2.0 : 4.5) * activeBoost;
    } else {
      s.trx = 0;
      s.try = 0;
      s.ttx = 0;
      s.tty = 0;
      s.tsx = 1;
      s.tsy = 1;
      s.tpx = 0;
      s.tpy = 0;
    }
  });
}

function tickPhysics(nowMs) {
  if (document.documentElement.classList.contains("low-ram-mode")) {
    for (const [el] of states.entries()) {
      if (el.style.transform) el.style.transform = "";
    }
    rafId = null;
    return;
  }
  if (pointerDirty) {
    updatePointerTargets();
  }
  const t = nowMs * 0.001;
  const kRot = 0.14;
  const dRot = 0.72;
  const kPos = 0.13;
  const dPos = 0.74;

  let anyMovingLens = false;

  for (const [el, s] of states.entries()) {
    if (!el.isConnected) {
      states.delete(el);
      continue;
    }

    [s.rx, s.vrx] = stepSpring(s.rx, s.vrx, s.trx, kRot, dRot);
    [s.ry, s.vry] = stepSpring(s.ry, s.vry, s.try, kRot, dRot);
    [s.tx, s.vtx] = stepSpring(s.tx, s.vtx, s.ttx, kPos, dPos);
    [s.ty, s.vty] = stepSpring(s.ty, s.vty, s.tty, kPos, dPos);
    [s.sx, s.vsx] = stepSpring(s.sx, s.vsx, s.tsx, 0.16, 0.7);
    [s.sy, s.vsy] = stepSpring(s.sy, s.vsy, s.tsy, 0.16, 0.7);
    s.px += (s.tpx - s.px) * 0.18;
    s.py += (s.tpy - s.py) * 0.18;

    const idleFloatY = s.floats && !el.matches(":active") ? Math.sin(t * 1.3 + s.phase) * 2.4 : 0;
    const idleFloatX = s.floats && !el.matches(":active") ? Math.cos(t * 0.92 + s.phase) * 1.1 : 0;

    const totalTx = s.tx + idleFloatX;
    const totalTy = s.ty + idleFloatY;

    const isSettled =
      Math.abs(s.rx) < 0.02 &&
      Math.abs(s.ry) < 0.02 &&
      Math.abs(totalTx) < 0.03 &&
      Math.abs(totalTy) < 0.03 &&
      Math.abs(s.sx - 1) < 0.001 &&
      Math.abs(s.sy - 1) < 0.001 &&
      Math.abs(s.vtx) < 0.02 &&
      Math.abs(s.vty) < 0.02;

    if (isSettled) {
      if (el.style.transform) {
        el.style.transform = "";
        if (el.hasAttribute("data-liquid-lens")) anyMovingLens = true;
      }
      el.style.setProperty("--px", "0px");
      el.style.setProperty("--py", "0px");
      continue;
    }

    if (el.hasAttribute("data-liquid-lens")) {
      anyMovingLens = true;
    }

    const isLarge = el.classList.contains("player-card") || el.classList.contains("topbar-capsule");
    const persp = isLarge ? 1200 : el.classList.contains("nav-ornament") ? 1100 : 820;

    el.style.transform =
      `perspective(${persp}px) translate3d(${totalTx.toFixed(2)}px, ${totalTy.toFixed(2)}px, 0) ` +
      `rotateX(${s.rx.toFixed(2)}deg) rotateY(${s.ry.toFixed(2)}deg) scale3d(${s.sx.toFixed(4)}, ${s.sy.toFixed(4)}, 1)`;
    el.style.setProperty("--px", `${s.px.toFixed(2)}px`);
    el.style.setProperty("--py", `${s.py.toFixed(2)}px`);
  }

  if (anyMovingLens) {
    getWebGLGlassEngine?.()?.trackLensesFor?.(90);
  }

  // Stop the rAF loop completely once pointer springs settle so idle RAM/CPU stays near zero.
  if (!document.hidden && nowMs - lastInteractionAt < 1100) {
    rafId = requestAnimationFrame(tickPhysics);
  } else {
    rafId = null;
  }
}

function wakePhysics() {
  lastInteractionAt = performance.now();
  if (!rafId && !document.hidden) {
    rafId = requestAnimationFrame(tickPhysics);
  }
}

export function initInteractiveGlassPhysics() {
  if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
    return;
  }
  document.documentElement.classList.add("physics-active");

  document.addEventListener(
    "pointermove",
    (e) => {
      if (document.documentElement.classList.contains("low-ram-mode")) return;
      pointer.x = e.clientX;
      pointer.y = e.clientY;
      pointer.active = true;
      pointerDirty = true;
      wakePhysics();
    },
    { passive: true }
  );

  // Tactile jelly squash on pointer press
  document.addEventListener(
    "pointerdown",
    (e) => {
      if (document.documentElement.classList.contains("low-ram-mode")) return;
      const target =
        e.target.closest?.(BASE_INTERACTIVE_SELECTOR) ||
        e.target.closest?.(SIDEBAR_ITEM_SELECTOR);
      if (!target) return;
      const s = getOrCreateState(target);
      s.sx = 0.94;
      s.sy = 0.94;
      s.vsx = -0.02;
      s.vsy = -0.02;
      wakePhysics();
    },
    { passive: true }
  );

  document.addEventListener(
    "pointerleave",
    () => {
      for (const s of states.values()) {
        s.trx = 0;
        s.try = 0;
        s.ttx = 0;
        s.tty = 0;
        s.tsx = 1;
        s.tsy = 1;
        s.tpx = 0;
        s.tpy = 0;
      }
      hideGlassTooltip();
    },
    { passive: true }
  );

  initGlassTooltips();
}

function hideGlassTooltip() {
  const tip = document.getElementById("glass-tooltip");
  if (tip) tip.classList.add("hidden");
}

function initGlassTooltips() {
  let hoverTarget = null;
  document.addEventListener(
    "pointerover",
    (e) => {
      const target = e.target.closest?.("[data-tooltip], [title]");
      const tip = document.getElementById("glass-tooltip");
      if (!tip || !target) return;
      if (hoverTarget === target && !tip.classList.contains("hidden")) return;
      const rawTitle = target.getAttribute("title");
      if (rawTitle) {
        target.setAttribute("data-tooltip", rawTitle);
        target.removeAttribute("title");
      }
      const text = target.getAttribute("data-tooltip");
      if (!text) return;

      hoverTarget = target;
      tip.textContent = text;
      tip.classList.remove("hidden");

      const r = target.getBoundingClientRect();
      const tw = tip.offsetWidth || 120;
      const th = tip.offsetHeight || 28;
      let left;
      let top;
      if (target.closest(".nav-ornament")) {
        // Place rail tooltips cleanly to the left of the vertical bar so they never overlap the brand badge
        left = r.left - tw - 12;
        if (left < 10) left = r.right + 12;
        top = r.top + r.height / 2 - th / 2;
      } else {
        left = r.left + r.width / 2 - tw / 2;
        left = Math.max(10, Math.min(window.innerWidth - tw - 10, left));
        top = r.top - th - 10;
        if (top < 10) top = r.bottom + 10;
      }
      top = Math.max(10, Math.min(window.innerHeight - th - 10, top));
      tip.style.left = `${Math.round(left)}px`;
      tip.style.top = `${Math.round(top)}px`;
    },
    { passive: true }
  );

  document.addEventListener(
    "pointerout",
    (e) => {
      if (!hoverTarget) return;
      const next = e.relatedTarget?.closest?.("[data-tooltip], [title]");
      if (next !== hoverTarget) {
        hoverTarget = null;
        hideGlassTooltip();
      }
    },
    { passive: true }
  );

  document.addEventListener("pointerdown", hideGlassTooltip, { passive: true });
}
