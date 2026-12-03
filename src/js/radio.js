/**
 * Live broadcast controller for Cairo Holy Quran Radio (إذاعة القرآن الكريم من القاهرة).
 */

const CAIRO_STREAM_URLS = [
  "https://stream.radiojar.com/8s5u5tpdtwzuv",
  "https://n0a.radiojar.com/8s5u5tpdtwzuv",
];

export class CairoQuranRadio {
  constructor(callbacks) {
    this.audio = new Audio();
    this.audio.preload = "none";
    this.callbacks = callbacks;
    this.active = false;
    this.isPlaying = false;
    this.urlIndex = 0;

    this.audio.addEventListener("playing", () => {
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
      if (this.urlIndex + 1 < CAIRO_STREAM_URLS.length) {
        this.urlIndex += 1;
        this.startStream();
      } else {
        this.stop();
        this.callbacks.onError?.("تعذر الاتصال ببث إذاعة القرآن الكريم — تأكد من اتصال الإنترنت.");
      }
    });
  }

  setVolume(volume) {
    this.audio.volume = Math.max(0, Math.min(1, volume));
  }

  startStream() {
    const url = CAIRO_STREAM_URLS[this.urlIndex];
    // Append cache-buster so reconnects always pull fresh live audio instead of stale buffer.
    this.audio.src = `${url}?t=${Date.now()}`;
    this.audio.load();
    this.audio.play().catch((err) => {
      console.warn("Radio playback interrupted:", err);
    });
  }

  start() {
    this.active = true;
    this.urlIndex = 0;
    this.callbacks.onStateChange?.({ active: true, playing: false, buffering: true });
    this.startStream();
  }

  stop() {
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
