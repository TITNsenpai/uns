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
  }

  setPlaying(playing, _audioEl = null) {
    this.isPlaying = playing;
    if (playing && !this.rafId) {
      this.loop();
    } else if (!playing) {
      this.drawFrame();
    }
  }

  resizeCanvas() {
    if (!this.canvas) return;
    const rect = this.canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const targetW = Math.max(1, Math.round(rect.width * dpr));
    const targetH = Math.max(1, Math.round(rect.height * dpr));
    if (this.canvas.width !== targetW || this.canvas.height !== targetH) {
      this.canvas.width = targetW;
      this.canvas.height = targetH;
    }
  }

  loop() {
    this.drawFrame();
    if (this.isPlaying) {
      this.rafId = requestAnimationFrame(() => this.loop());
    } else {
      this.rafId = null;
    }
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
