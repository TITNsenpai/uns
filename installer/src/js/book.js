/**
 * 3D Blank Open Book animation controller:
 * - Flips a page on every installation step
 * - Progressively brightens page illumination (--book-glow)
 * - Performs the zoom-in + radiant bloom finale on "Open Now"
 */

import { installerSfx } from "./sfx.js";

const FLOATING_RECITERS = [
  { name: "محمود خليل الحصري", role: "شيخ المقارئ المصرية", img: "assets/reciters/husary.jpg" },
  { name: "محمد صديق المنشاوي", role: "الصوت الباكي الخاشع", img: "assets/reciters/minshawi.jpg" },
  { name: "عبدالباسط عبدالصمد", role: "الحنجرة الذهبية", img: "assets/reciters/abdulbasit.jpg" },
  { name: "محمد محمود الطبلاوي", role: "سلطان القراءات", img: "assets/reciters/tablawi.jpg" },
  { name: "محمد أيوب", role: "المقام الحجازي النبوي", img: "assets/reciters/ayyub.jpg" },
  { name: "مشاري العفاسي", role: "الترتيل الندي المعاصر", img: "assets/reciters/afasy.jpg" },
  { name: "ماهر المعيقلي", role: "إمام المسجد الحرام", img: "assets/reciters/muaiqly.jpg" },
  { name: "عبدالرحمن السديس", role: "إمام الحرم المكي", img: "assets/reciters/sudais.jpg" },
  { name: "سعود الشريم", role: "منبر الحرم المكي", img: "assets/reciters/shuraim.jpg" },
  { name: "أبو بكر الشاطري", role: "تلاوات التراويح الخاشعة", img: "assets/reciters/shatri.jpg" },
  { name: "إدريس أبكر", role: "قارئ الخشوع", img: "assets/reciters/abkar.jpg" },
  { name: "ياسر الدوسري", role: "تلاوات خاشعة", img: "assets/reciters/dosari.jpg" },
  { name: "ناصر القطامي", role: "الصوت الروحاني", img: "assets/reciters/qatami.jpg" },
  { name: "سعد الغامدي", role: "الترتيل الواضح", img: "assets/reciters/ghamdi.jpg" },
];

export class AnimatedBookStage {
  constructor() {
    this.stage = document.getElementById("book-stage");
    this.veil = document.getElementById("radiant-veil");
    this.leaves = Array.from(document.querySelectorAll(".book-leaf"));
    this.floatLayer = document.getElementById("book-floating-reciters");
    this.waveCursor = 0;
    this.waveIdx = 0;
    this.ambientTimer = null;
    this.idlePageStep = 0;
    for (const rec of FLOATING_RECITERS) {
      const preload = new Image();
      preload.src = rec.img;
    }
  }

  startAmbientReciterCycle() {
    this.spawnReciterWave(3);
    if (this.ambientTimer) clearInterval(this.ambientTimer);
    this.ambientTimer = setInterval(() => {
      this.idlePageStep = (this.idlePageStep % 4) + 1;
      for (const leaf of this.leaves) {
        leaf.classList.toggle("is-flipped", Number(leaf.dataset.leaf) <= this.idlePageStep);
      }
      this.spawnReciterWave(3);
    }, 3400);
  }

  stopAmbientCycle() {
    if (this.ambientTimer) {
      clearInterval(this.ambientTimer);
      this.ambientTimer = null;
    }
  }

  spawnReciterWave(count = 3) {
    if (!this.floatLayer) return;
    while (this.floatLayer.children.length > Math.max(0, 3 - count)) {
      this.floatLayer.firstElementChild?.remove();
    }
    // Fan 3 vertical Liquid Glass Coverflow cards out from the center spine of the open 3D book
    const fanSlots = [
      { endX: "-176px", rot: "-9deg", ry: "14deg" },
      { endX: "0px", rot: "0deg", ry: "0deg" },
      { endX: "176px", rot: "9deg", ry: "-14deg" },
    ];
    const waveIdx = this.waveIdx;
    this.waveIdx = (this.waveIdx + 1) % fanSlots.length;
    for (let i = 0; i < count; i += 1) {
      const rec = FLOATING_RECITERS[this.waveCursor % FLOATING_RECITERS.length];
      const slot = fanSlots[(i + waveIdx) % fanSlots.length];
      this.waveCursor += 1;

      const card = document.createElement("div");
      card.className = "book-float-card";
      card.style.setProperty("--fc-end-x", slot.endX);
      card.style.setProperty("--fc-rot", slot.rot);
      card.style.setProperty("--fc-ry", slot.ry);
      card.style.animationDelay = `${i * 150}ms`;
      card.innerHTML = `
        <div class="book-float-portrait-ring">
          <img class="book-float-avatar" src="${rec.img}" alt="" />
        </div>
        <div class="book-float-meta">
          <div class="book-float-name">${rec.name}</div>
          <div class="book-float-role">${rec.role}</div>
        </div>
      `;
      this.floatLayer.appendChild(card);
      setTimeout(() => card.remove(), 5100);
    }
  }

  setGlow(level) {
    document.documentElement.style.setProperty("--book-glow", String(level));
  }

  reset() {
    this.stopAmbientCycle();
    this.stage?.classList.remove("is-opening");
    this.veil?.classList.remove("is-active");
    for (const leaf of this.leaves) {
      leaf.classList.remove("is-flipped");
    }
    this.setGlow(0.14);
  }

  flipToStep(stepNumber) {
    this.stopAmbientCycle();
    const glowLevels = [0.14, 0.38, 0.62, 0.84, 1.0];
    this.setGlow(glowLevels[stepNumber] ?? 1.0);

    for (const leaf of this.leaves) {
      const idx = Number(leaf.dataset.leaf);
      leaf.classList.toggle("is-flipped", idx <= stepNumber);
    }
    installerSfx.pageFlip();
    this.spawnReciterWave(2);
  }

  async playZoomOpenFinale() {
    this.stopAmbientCycle();
    installerSfx.complete();
    this.setGlow(1.45);
    this.stage?.classList.add("is-opening");
    await new Promise((r) => setTimeout(r, 420));
    this.veil?.classList.add("is-active");
    await new Promise((r) => setTimeout(r, 780));
  }
}
