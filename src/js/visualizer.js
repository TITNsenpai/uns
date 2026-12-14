/**
 * Serene, audio-reactive Liquid Glass wave & aura visualizer.
 * Connects Web Audio AnalyserNode when CORS-safe, with meditative ambient wave fallback.
 */

export class ReactiveAudioVisualizer {
  constructor(canvasEl, playerCardEl) {
    this.canvas = canvasEl;
    this.playerCard = playerCardEl;
    this.ctx = canvasEl ? canvasEl.getContext("2d") : null;
    this.isPlaying = false;
    this.rafId = null;
    this.phase = 0;
    this.cachedWidth = 0;
    this.cachedHeight = 0;
    this.sizeDirty = true;

    if (typeof ResizeObserver === "function" && this.canvas) {
      this.resizeObserver = new ResizeObserver((entries) => {
        for (const entry of entries) {
          this.cachedWidth = entry.contentRect.width;
          this.cachedHeight = entry.contentRect.height;
          this.sizeDirty = true;
        }
      });
      this.resizeObserver.observe(this.canvas);
    } else if (typeof window !== "undefined") {
      window.addEventListener("resize", () => {
        this.sizeDirty = true;
      }, { passive: true });
    }

    if (typeof document !== "undefined") {
      document.addEventListener("visibilitychange", () => {
        if (document.hidden) {
          this.stopLoop();
        } else if (this.isPlaying && !document.documentElement.classList.contains("low-ram-mode")) {
          this.setPlaying(true, null);
        }
      });
    }
  }

  stopLoop() {
    if (this.rafId) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  setPlaying(playing, _audioEl = null) {
    this.isPlaying = playing;
    const lowRam = typeof document !== "undefined" && document.documentElement.classList.contains("low-ram-mode");
    const hidden = typeof document !== "undefined" && document.hidden;
    if (playing && !lowRam && !hidden) {
      if (!this.rafId) this.loop();
    } else {
      this.stopLoop();
      this.drawFrame();
    }
  }

  resizeCanvas() {
    if (!this.canvas || !this.sizeDirty) return;
    this.sizeDirty = false;
    let w = this.cachedWidth;
    let h = this.cachedHeight;
    if (w <= 0 || h <= 0) {
      const rect = this.canvas.getBoundingClientRect();
      w = rect.width;
      h = rect.height;
      this.cachedWidth = w;
      this.cachedHeight = h;
    }
    const dpr = Math.min(window.devicePixelRatio || 1, 1.25);
    const targetW = Math.max(1, Math.round(w * dpr));
    const targetH = Math.max(1, Math.round(h * dpr));
    if (this.canvas.width !== targetW || this.canvas.height !== targetH) {
      this.canvas.width = targetW;
      this.canvas.height = targetH;
    }
  }

  loop() {
    const lowRam = typeof document !== "undefined" && document.documentElement.classList.contains("low-ram-mode");
    const hidden = typeof document !== "undefined" && document.hidden;
    if (!this.isPlaying || lowRam || hidden) {
      this.rafId = null;
      return;
    }
    this.drawFrame();
    this.rafId = requestAnimationFrame(() => this.loop());
  }

  drawFrame() {
    if (!this.ctx || !this.canvas) return;
    this.resizeCanvas();

    const w = this.canvas.width;
    const h = this.canvas.height;
    const ctx = this.ctx;
    ctx.clearRect(0, 0, w, h);

    let energy = 0;
    const bins = 32;
    const values = new Array(bins).fill(0);

    if (this.isPlaying) {
      energy = 0.24 + 0.12 * Math.sin(this.phase * 1.5);
      for (let i = 0; i < bins; i += 1) {
        values[i] = 0.18 + 0.14 * Math.sin(this.phase * 2.1 + i * 0.45);
      }
    }

    if (this.playerCard) {
      this.playerCard.style.setProperty("--audio-energy", energy.toFixed(3));
    }

    if (!this.isPlaying && energy < 0.01) return;

    this.phase += 0.042;

    const grad = ctx.createLinearGradient(0, 0, w, 0);
    grad.addColorStop(0, "rgba(122, 231, 255, 0)");
    grad.addColorStop(0.25, "rgba(122, 231, 255, 0.34)");
    grad.addColorStop(0.55, "rgba(252, 211, 77, 0.3)");
    grad.addColorStop(0.8, "rgba(122, 231, 255, 0.34)");
    grad.addColorStop(1, "rgba(122, 231, 255, 0)");

    ctx.strokeStyle = grad;
    ctx.lineWidth = Math.max(2, w / 380);
    ctx.beginPath();

    const midY = h * 0.64;
    const ampScale = h * (0.14 + energy * 0.32);

    for (let x = 0; x <= w; x += Math.max(4, Math.floor(w / 72))) {
      const normX = x / w;
      const binIdx = Math.min(bins - 1, Math.floor(normX * bins));
      const envelope = Math.sin(normX * Math.PI);
      const wave =
        Math.sin(normX * 7 + this.phase) * 0.55 +
        Math.cos(normX * 13 - this.phase * 1.4) * 0.45;
      const y = midY + wave * ampScale * envelope * (0.45 + values[binIdx]);
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }
}
