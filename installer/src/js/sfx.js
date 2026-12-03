/**
 * Real nature-recorded soft water droplets & calm ocean waves for Uns Installer.
 * Zero synthesized tones or music — decodes field-recorded MP3 clips from
 * `assets/sfx/` into AudioBuffers for silk-smooth tactile feedback.
 */

const SFX_FILES = {
  tap: "assets/sfx/tap.mp3",
  toggleOn: "assets/sfx/toggle_on.mp3",
  toggleOff: "assets/sfx/toggle_off.mp3",
  complete: "assets/sfx/complete.mp3",
  pageFlip: "assets/sfx/wave_card.mp3",
  stepTone: "assets/sfx/wave_open.mp3",
};

class InstallerSfxEngine {
  constructor() {
    this.ctx = null;
    this.enabled = true;
    this.buffers = new Map();
    this.loading = new Map();
    this.fallbackAudios = new Map();
    this.lastPlayed = new Map();
    this.preloaded = false;
  }

  setEnabled(flag) {
    this.enabled = Boolean(flag);
  }

  ensureContext() {
    if (!this.enabled) return null;
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return null;
    if (!this.ctx) {
      try {
        this.ctx = new AudioCtx();
      } catch {
        return null;
      }
    }
    if (this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    if (!this.preloaded) {
      this.preloaded = true;
      for (const key of Object.keys(SFX_FILES)) {
        this.loadClip(key);
      }
    }
    return this.ctx;
  }

  async loadClip(key) {
    if (this.buffers.has(key)) return this.buffers.get(key);
    if (this.loading.has(key)) return this.loading.get(key);

    const url = SFX_FILES[key];
    const ctx = this.ctx;
    if (!url || !ctx || typeof fetch !== "function") return null;

    const promise = (async () => {
      try {
        const res = await fetch(url);
        if (!res.ok) return null;
        const arr = await res.arrayBuffer();
        const decoded = await ctx.decodeAudioData(arr);
        this.buffers.set(key, decoded);
        return decoded;
      } catch {
        return null;
      } finally {
        this.loading.delete(key);
      }
    })();

    this.loading.set(key, promise);
    return promise;
  }

  canTrigger(key, minGapMs = 55) {
    if (!this.enabled) return false;
    const now = performance.now();
    if (this.lastPlayed.has(key) && now - this.lastPlayed.get(key) < minGapMs) return false;
    this.lastPlayed.set(key, now);
    return true;
  }

  playBuffer(key, volume = 0.78, minGapMs = 55) {
    if (!this.canTrigger(key, minGapMs)) return;

    const finalVol = volume * 0.65;
    const ctx = this.ensureContext();
    if (!ctx) {
      this.playFallbackAudio(key, Math.min(0.85, finalVol));
      return;
    }

    const buf = this.buffers.get(key);
    if (buf) {
      this.triggerBufferNode(ctx, buf, finalVol);
      return;
    }

    this.loadClip(key).then((loaded) => {
      if (loaded && this.enabled) {
        this.triggerBufferNode(ctx, loaded, finalVol);
      }
    });
  }

  triggerBufferNode(ctx, buffer, volume) {
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    src.playbackRate.value = 0.97 + Math.random() * 0.06;
    const gain = ctx.createGain();
    gain.gain.setValueAtTime(Math.max(0.01, Math.min(0.85, volume)), ctx.currentTime);
    src.connect(gain);
    gain.connect(ctx.destination);
    src.start(0);
  }

  playFallbackAudio(key, volume) {
    const url = SFX_FILES[key];
    if (!url || typeof Audio !== "function") return;
    let pool = this.fallbackAudios.get(key);
    if (!pool) {
      pool = [];
      this.fallbackAudios.set(key, pool);
    }
    let a = pool.find((el) => el.paused || el.ended);
    if (!a && pool.length < 3) {
      a = new Audio(url);
      a.preload = "auto";
      pool.push(a);
    }
    if (a) {
      a.currentTime = 0;
      a.volume = Math.max(0.02, Math.min(1, volume));
      a.play().catch(() => {});
    }
  }

  tap() {
    this.playBuffer("tap", 0.72, 50);
  }

  toggle(on = true) {
    this.playBuffer(on ? "toggleOn" : "toggleOff", 0.78, 60);
  }

  pageFlip() {
    this.playBuffer("pageFlip", 0.68, 180);
  }

  stepTone(_stepIdx = 1) {
    this.playBuffer("stepTone", 0.68, 160);
  }

  complete() {
    this.playBuffer("complete", 0.88, 300);
  }
}

export const installerSfx = new InstallerSfxEngine();
