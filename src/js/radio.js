/**
 * Live broadcast controller for Cairo Holy Quran Radio (إذاعة القرآن الكريم من القاهرة).
 */

const CAIRO_STREAM_URLS = [
  "https://stream.radiojar.com/8s5u5tpdtwzuv",
  "https://awwabradio.com/cairo",
  "https://radio.xecod.com/station/quran-cairo",
  "https://backup.qurango.net/radio/mix",
];

const CONNECT_TIMEOUT_MS = 8000;

export class CairoQuranRadio {
  constructor(callbacks) {
    this.audio = new Audio();
    this.audio.preload = "none";
    this.callbacks = callbacks;
    this.active = false;
    this.isPlaying = false;
    this.urlIndex = 0;
    this.streamToken = 0;
    this.connectTimer = null;

    this.audio.addEventListener("playing", () => {
      this.clearConnectTimer();
      this.isPlaying = true;
      this.callbacks.onStateChange?.({ active: this.active, playing: true, buffering: false });
    });

    this.audio.addEventListener("waiting", () => {
      if (this.active) {
        this.callbacks.onStateChange?.({ active: true, playing: false, buffering: true });
      }
    });

    this.audio.addEventListener("pause", () => {
      this.isPlaying = false;
      this.callbacks.onStateChange?.({ active: this.active, playing: false, buffering: false });
    });

    this.audio.addEventListener("error", () => {
      if (!this.active) return;
      this.advanceOrFail();
    });
  }

  clearConnectTimer() {
    if (this.connectTimer !== null) {
      clearTimeout(this.connectTimer);
      this.connectTimer = null;
    }
  }

  advanceOrFail() {
    if (!this.active) return;
    this.clearConnectTimer();
    if (this.urlIndex + 1 < CAIRO_STREAM_URLS.length) {
      this.urlIndex += 1;
      this.startStream();
    } else {
      this.stop();
      this.callbacks.onError?.("تعذر الاتصال ببث إذاعة القرآن الكريم — تأكد من اتصال الإنترنت.");
    }
  }

  setVolume(volume) {
    this.audio.volume = Math.max(0, Math.min(1, volume));
  }

  async startStream() {
    const token = ++this.streamToken;
    this.clearConnectTimer();
    let url = CAIRO_STREAM_URLS[this.urlIndex];
    if (
      url.includes("radiojar.com") &&
      typeof window !== "undefined" &&
      window.__UNS_TARGET__ === "linux" &&
      typeof window.__TAURI__?.core?.invoke === "function"
    ) {
      try {
        url = await window.__TAURI__.core.invoke("resolve_radio_stream_url", { url });
      } catch (err) {
        console.warn("Radio HTTPS redirect resolution failed:", err);
        if (token === this.streamToken && this.active) {
          this.advanceOrFail();
        }
        return;
      }
    }
    if (token !== this.streamToken || !this.active) return;

    this.connectTimer = setTimeout(() => {
      if (token === this.streamToken && this.active && !this.isPlaying) {
        this.advanceOrFail();
      }
    }, CONNECT_TIMEOUT_MS);

    this.audio.src = url;
    this.audio.load();
    this.audio.play().catch((err) => {
      if (err?.name === "AbortError" || token !== this.streamToken || !this.active) {
        return;
      }
      console.warn("Radio playback interrupted:", err);
      this.advanceOrFail();
    });
  }

  start() {
    this.active = true;
    this.urlIndex = 0;
    this.callbacks.onStateChange?.({ active: true, playing: false, buffering: true });
    this.startStream();
  }

  stop() {
    this.streamToken += 1;
    this.clearConnectTimer();
    this.active = false;
    this.isPlaying = false;
    this.audio.pause();
    this.audio.removeAttribute("src");
    this.audio.load();
    this.callbacks.onStateChange?.({ active: false, playing: false, buffering: false });
  }

  toggle() {
    if (this.active) {
      this.stop();
      return false;
    }
    this.start();
    return true;
  }
}
