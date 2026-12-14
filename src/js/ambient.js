/**
 * Real Nature Field-Recording Multi-Channel Ambient Mixer (100% Real Recorded Audio)
 * 12 curated real stereo nature recordings bundled locally in assets/ambient/.
 */

export const AMBIENT_TRACKS = [
  { id: "rain", label: "مطر هادئ على الأوراق", src: "assets/ambient/rain.mp3" },
  { id: "rain_window", label: "مطر على الزجاج", src: "assets/ambient/rain_window.mp3" },
  { id: "heavy_rain", label: "مطر غزير", src: "assets/ambient/heavy_rain.mp3" },
  { id: "ocean", label: "أمواج البحر", src: "assets/ambient/ocean.mp3" },
  { id: "river", label: "جدول ونهر هادئ", src: "assets/ambient/river.mp3" },
  { id: "waterfall", label: "شلال طبيعي", src: "assets/ambient/waterfall.mp3" },
  { id: "droplets", label: "قطرات ندى", src: "assets/ambient/droplets.mp3" },
  { id: "wind", label: "حفيف الرياح والأشجار", src: "assets/ambient/wind.mp3" },
  { id: "birds", label: "عصافير الفجر", src: "assets/ambient/birds.mp3" },
  { id: "jungle", label: "غابة وطيور حية", src: "assets/ambient/jungle.mp3" },
  { id: "thunder", label: "رعد بعيد", src: "assets/ambient/thunder.mp3" },
  { id: "campfire", label: "مدفأة وحطب هادئ", src: "assets/ambient/campfire.mp3" },
];

export class AmbientMixer {
  constructor() {
    this.audios = {};
    this.levels = {};
    for (const t of AMBIENT_TRACKS) {
      this.levels[t.id] = 0;
    }

    // Resume any active ambient track automatically on next user gesture if WebView deferred autoplay
    window.addEventListener(
      "pointerdown",
      () => {
        for (const t of AMBIENT_TRACKS) {
          const lvl = this.levels[t.id] || 0;
          const audio = this.audios[t.id];
          if (lvl > 0.01 && audio?.paused) {
            audio.play().catch(() => {});
          }
        }
      },
      { passive: true }
    );
  }

  getOrCreateAudio(name) {
    if (this.audios[name]) return this.audios[name];
    const track = AMBIENT_TRACKS.find((t) => t.id === name);
    if (!track) return null;

    const audio = new Audio(track.src);
    audio.loop = true;
    audio.preload = "auto";
    audio.volume = 0;
    this.audios[name] = audio;
    return audio;
  }

  setLevel(name, value) {
    const clamped = Math.max(0, Math.min(1, Number(value)));
    this.levels[name] = clamped;

    const audio = this.getOrCreateAudio(name);
    if (!audio) return;

    audio.volume = Math.min(1, clamped * 0.92);
    if (clamped > 0.01) {
      if (audio.paused) {
        audio.play().catch((err) => console.warn(`Ambient track ${name} play deferred:`, err));
      }
    } else {
      audio.pause();
      audio.removeAttribute("src");
      audio.load();
      delete this.audios[name];
    }
  }

  muteAll() {
    for (const t of AMBIENT_TRACKS) {
      this.levels[t.id] = 0;
      const audio = this.audios[t.id];
      if (audio) {
        audio.pause();
        audio.removeAttribute("src");
        audio.load();
        delete this.audios[t.id];
      }
    }
  }

  isAnyActive() {
    return Object.values(this.levels).some((v) => v > 0.01);
  }

  fade(ratio = 1) {
    const r = Math.max(0, Math.min(1, Number(ratio) || 0));
    for (const t of AMBIENT_TRACKS) {
      const a = this.audios[t.id];
      if (a) {
        a.volume = Math.min(1, (this.levels[t.id] || 0) * 0.92 * r);
      }
    }
  }
}
