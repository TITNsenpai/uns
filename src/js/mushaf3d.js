/**
 * Authentic 3D Vintage Mushaf Controller (604 Uthmani pages, 30 Juz)
 * Shared across Web, Windows WebView fallback, Android Phone/Tablet, and Android TV.
 */
import { formatAyahText, toArabicDigits } from "./quran_data.js";

export class Mushaf3DController {
  constructor(opts = {}) {
    this.surahs = [];
    this.pageMap = new Map(); // page 1..604 -> array of { surah, ayah, isSurahStart, text, juz }
    this.surahStartPage = new Map();
    this.juzStartPage = new Map();
    this.currentPage = 1; // odd right leaf page in 2-page spread, exact page on single-leaf mobile
    this.lightMode = "warm"; // warm | lantern | sepia
    this.onAyahPlay = opts.onAyahPlay || (() => {});
    this.isFlipping = false;

    this.els = {};
  }

  init(surahs) {
    this.surahs = Array.isArray(surahs) ? surahs : [];
    this.pageMap.clear();
    this.surahStartPage.clear();
    this.juzStartPage.clear();

    for (const s of this.surahs) {
      for (const ay of s.ayahs || []) {
        const p = Math.max(1, Math.min(604, Number(ay.p) || 1));
        const j = Math.max(1, Math.min(30, Number(ay.j) || 1));
        if (!this.surahStartPage.has(s.n)) {
          this.surahStartPage.set(s.n, p);
        }
        if (!this.juzStartPage.has(j)) {
          this.juzStartPage.set(j, p);
        }
        if (!this.pageMap.has(p)) {
          this.pageMap.set(p, []);
        }
        this.pageMap.get(p).push({
          surah: s,
          ayah: ay,
          isSurahStart: ay.n === 1,
          text: formatAyahText(s.n, ay),
          juz: j,
        });
      }
    }

    this.cacheDom();
    this.populateSelectors();
    this.bindEvents();
    this.renderSpread();
  }

  cacheDom() {
    const ids = [
      "mushaf3d-panel",
      "m3d-stage",
      "m3d-book",
      "m3d-leaf-right",
      "m3d-leaf-left",
      "m3d-flip-sheet",
      "m3d-flip-front",
      "m3d-flip-back",
      "m3d-stack-right",
      "m3d-stack-left",
      "m3d-prev-btn",
      "m3d-next-btn",
      "m3d-surah-select",
      "m3d-juz-select",
      "m3d-page-input",
      "m3d-page-meta",
      "m3d-light-btn",
      "m3d-mob-prev-btn",
      "m3d-mob-next-btn",
      "m3d-mob-jump-btn",
      "m3d-mob-meta",
      "m3d-jump-sheet",
      "close-m3d-jump-btn",
      "m3d-mob-surah-select",
      "m3d-mob-juz-select",
      "m3d-mob-page-input",
      "m3d-mob-go-btn",
      "m3d-mob-light-btn",
    ];
    for (const id of ids) {
      this.els[id] = document.getElementById(id);
    }
  }

  populateSelectors() {
    const surahSelects = [this.els["m3d-surah-select"], this.els["m3d-mob-surah-select"]].filter(Boolean);
    for (const sSel of surahSelects) {
      if (sSel.children.length === 0) {
        for (const s of this.surahs) {
          const opt = document.createElement("option");
          opt.value = String(s.n);
          opt.textContent = `${toArabicDigits(s.n)} • ${s.name}`;
          sSel.appendChild(opt);
        }
      }
    }
    const juzSelects = [this.els["m3d-juz-select"], this.els["m3d-mob-juz-select"]].filter(Boolean);
    for (const jSel of juzSelects) {
      if (jSel.children.length === 0) {
        for (let j = 1; j <= 30; j += 1) {
          const opt = document.createElement("option");
          opt.value = String(j);
          opt.textContent = `الجزء ${toArabicDigits(j)}`;
          jSel.appendChild(opt);
        }
      }
    }
  }

  bindEvents() {
    this.els["m3d-prev-btn"]?.addEventListener("click", () => this.stepPage(-1));
    this.els["m3d-next-btn"]?.addEventListener("click", () => this.stepPage(1));
    this.els["m3d-mob-prev-btn"]?.addEventListener("click", () => this.stepPage(-1));
    this.els["m3d-mob-next-btn"]?.addEventListener("click", () => this.stepPage(1));
    this.els["m3d-mob-jump-btn"]?.addEventListener("click", () => {
      this.els["m3d-jump-sheet"]?.classList.remove("hidden");
    });
    this.els["close-m3d-jump-btn"]?.addEventListener("click", () => {
      this.els["m3d-jump-sheet"]?.classList.add("hidden");
    });
    this.els["m3d-jump-sheet"]?.addEventListener("click", (e) => {
      if (e.target === this.els["m3d-jump-sheet"]) {
        this.els["m3d-jump-sheet"]?.classList.add("hidden");
      }
    });

    this.els["m3d-surah-select"]?.addEventListener("change", (e) => {
      this.goToSurah(Number(e.target.value));
    });
    this.els["m3d-mob-surah-select"]?.addEventListener("change", (e) => {
      this.goToSurah(Number(e.target.value));
      this.els["m3d-jump-sheet"]?.classList.add("hidden");
    });
    this.els["m3d-juz-select"]?.addEventListener("change", (e) => {
      this.goToJuz(Number(e.target.value));
    });
    this.els["m3d-mob-juz-select"]?.addEventListener("change", (e) => {
      this.goToJuz(Number(e.target.value));
      this.els["m3d-jump-sheet"]?.classList.add("hidden");
    });
    this.els["m3d-page-input"]?.addEventListener("change", (e) => {
      this.goToPage(Number(e.target.value) || 1);
    });
    this.els["m3d-mob-go-btn"]?.addEventListener("click", () => {
      this.goToPage(Number(this.els["m3d-mob-page-input"]?.value) || 1);
      this.els["m3d-jump-sheet"]?.classList.add("hidden");
    });
    this.els["m3d-light-btn"]?.addEventListener("click", () => this.cycleLight());
    this.els["m3d-mob-light-btn"]?.addEventListener("click", () => this.cycleLight());

    let resizeRaf = 0;
    let lastSingle = this.isSingleLeafViewport();
    window.addEventListener("resize", () => {
      if (resizeRaf) return;
      resizeRaf = requestAnimationFrame(() => {
        resizeRaf = 0;
        const nowSingle = this.isSingleLeafViewport();
        if (nowSingle !== lastSingle) {
          lastSingle = nowSingle;
          if (!nowSingle && this.currentPage % 2 === 0) {
            this.currentPage = Math.max(1, this.currentPage - 1);
          }
          this.renderSpread();
        }
      });
    });

    // Click right leaf -> previous page, left leaf -> next page (on empty margin), or play clicked ayah
    this.els["m3d-leaf-right"]?.addEventListener("click", (e) => {
      const ayahEl = e.target.closest?.("[data-m3d-ayah]");
      if (ayahEl) {
        this.onAyahPlay(Number(ayahEl.dataset.m3dSurah), Number(ayahEl.dataset.m3dAyah));
        return;
      }
      this.stepPage(-1);
    });
    this.els["m3d-leaf-left"]?.addEventListener("click", (e) => {
      const ayahEl = e.target.closest?.("[data-m3d-ayah]");
      if (ayahEl) {
        this.onAyahPlay(Number(ayahEl.dataset.m3dSurah), Number(ayahEl.dataset.m3dAyah));
        return;
      }
      this.stepPage(1);
    });

    // Touch swipe for phones/tablets
    let touchStartX = null;
    const book = this.els["m3d-book"];
    book?.addEventListener(
      "touchstart",
      (e) => {
        touchStartX = e.touches?.[0]?.clientX ?? null;
      },
      { passive: true }
    );
    book?.addEventListener(
      "touchend",
      (e) => {
        if (touchStartX === null) return;
        const endX = e.changedTouches?.[0]?.clientX ?? touchStartX;
        const dx = endX - touchStartX;
        touchStartX = null;
        if (Math.abs(dx) > 42) {
          // RTL Arabic Mushaf: swiping right->left goes next page; left->right goes prev page
          this.stepPage(dx < 0 ? 1 : -1);
        }
      },
      { passive: true }
    );
  }

  isSingleLeafViewport() {
    const dc = document.documentElement.dataset.deviceClass;
    if (dc === "phone") return true;
    return window.innerWidth < 840;
  }

  cycleLight() {
    const order = ["warm", "lantern", "sepia"];
    const labels = {
      warm: "نهاري دافئ",
      lantern: "مصباح ليلي",
      sepia: "عتيق مذهّب",
    };
    const next = order[(order.indexOf(this.lightMode) + 1) % order.length];
    this.lightMode = next;
    if (this.els["mushaf3d-panel"]) {
      this.els["mushaf3d-panel"].dataset.m3dLight = next;
    }
    if (this.els["m3d-light-btn"]) {
      this.els["m3d-light-btn"].textContent = labels[next];
    }
    if (this.els["m3d-mob-light-btn"]) {
      this.els["m3d-mob-light-btn"].textContent = `إضاءة الورق: ${labels[next]}`;
    }
  }

  goToSurah(surahNum) {
    const p = this.surahStartPage.get(Number(surahNum)) || 1;
    this.goToPage(p);
  }

  goToJuz(juzNum) {
    const p = this.juzStartPage.get(Number(juzNum)) || 1;
    this.goToPage(p);
  }

  goToPage(pageNum, animateDir = 0) {
    const target = Math.max(1, Math.min(604, Math.round(Number(pageNum) || 1)));
    const single = this.isSingleLeafViewport();
    const norm = single ? target : target % 2 === 1 ? target : Math.max(1, target - 1);
    if (animateDir !== 0 && !this.isFlipping) {
      this.animateFlip(norm, animateDir);
    } else {
      this.currentPage = norm;
      this.renderSpread();
    }
  }

  stepPage(dir) {
    const step = this.isSingleLeafViewport() ? 1 : 2;
    const next = Math.max(1, Math.min(this.isSingleLeafViewport() ? 604 : 603, this.currentPage + dir * step));
    if (next === this.currentPage) return;
    this.goToPage(next, dir);
  }

  animateFlip(nextPage, dir) {
    const sheet = this.els["m3d-flip-sheet"];
    if (!sheet) {
      this.currentPage = nextPage;
      this.renderSpread();
      return;
    }
    this.isFlipping = true;
    const oldPage = this.currentPage;
    if (this.els["m3d-flip-front"]) {
      this.els["m3d-flip-front"].innerHTML = this.buildLeafHtml(oldPage, true);
    }
    if (this.els["m3d-flip-back"]) {
      this.els["m3d-flip-back"].innerHTML = this.buildLeafHtml(nextPage, false);
    }
    sheet.classList.remove("hidden", "flip-fwd", "flip-back");
    void sheet.offsetWidth;
    sheet.classList.add(dir > 0 ? "flip-fwd" : "flip-back");

    setTimeout(() => {
      this.currentPage = nextPage;
      this.renderSpread();
    }, 240);

    setTimeout(() => {
      sheet.classList.add("hidden");
      sheet.classList.remove("flip-fwd", "flip-back");
      this.isFlipping = false;
    }, 520);
  }

  highlightActiveAyah(surahNum, ayahNum) {
    if (!this.els["mushaf3d-panel"] || this.els["mushaf3d-panel"].classList.contains("hidden")) return;
    const all = this.els["mushaf3d-panel"].querySelectorAll("[data-m3d-ayah]");
    all.forEach((el) => {
      const match =
        Number(el.dataset.m3dSurah) === Number(surahNum) &&
        Number(el.dataset.m3dAyah) === Number(ayahNum);
      el.classList.toggle("is-playing-ayah", match);
    });
  }

  renderSpread() {
    const single = this.isSingleLeafViewport();
    this.els["mushaf3d-panel"]?.classList.toggle("is-single-leaf", single);
    const rightPage = this.currentPage;
    const leftPage = Math.min(604, rightPage + 1);

    if (this.els["m3d-leaf-right"]) {
      this.els["m3d-leaf-right"].innerHTML = this.buildLeafHtml(rightPage, true);
    }
    if (this.els["m3d-leaf-left"]) {
      this.els["m3d-leaf-left"].innerHTML = single ? "" : this.buildLeafHtml(leftPage, false);
    }

    // Stacked page edge thickness reflects real reading progress (1..604)
    const ratio = rightPage / 604;
    const rW = Math.round(6 + ratio * 16);
    const lW = Math.round(6 + (1 - ratio) * 16);
    if (this.els["m3d-stack-right"]) this.els["m3d-stack-right"].style.width = `${rW}px`;
    if (this.els["m3d-stack-left"]) this.els["m3d-stack-left"].style.width = `${lW}px`;

    const items = this.pageMap.get(rightPage) || [];
    const first = items[0];
    if (first) {
      if (this.els["m3d-surah-select"]) this.els["m3d-surah-select"].value = String(first.surah.n);
      if (this.els["m3d-mob-surah-select"]) this.els["m3d-mob-surah-select"].value = String(first.surah.n);
      if (this.els["m3d-juz-select"]) this.els["m3d-juz-select"].value = String(first.juz);
      if (this.els["m3d-mob-juz-select"]) this.els["m3d-mob-juz-select"].value = String(first.juz);
      if (this.els["m3d-page-meta"]) {
        this.els["m3d-page-meta"].textContent = `${first.surah.name} • الجزء ${toArabicDigits(first.juz)} • ص ${toArabicDigits(rightPage)} من ٦٠٤`;
      }
      if (this.els["m3d-mob-meta"]) {
        this.els["m3d-mob-meta"].textContent = `صفحة ${toArabicDigits(rightPage)} • ${first.surah.name}`;
      }
    }
    if (this.els["m3d-page-input"]) {
      this.els["m3d-page-input"].value = String(rightPage);
    }
    if (this.els["m3d-mob-page-input"]) {
      this.els["m3d-mob-page-input"].value = String(rightPage);
    }
  }

  buildLeafHtml(pageNum, isRightLeaf) {
    const items = this.pageMap.get(pageNum) || [];
    if (items.length === 0) {
      return `<div class="m3d-frame"><div class="m3d-empty">صفحة ${toArabicDigits(pageNum)}</div></div>`;
    }
    const hdrSurah = items[0].surah.name;
    const hdrJuz = `الجزء ${toArabicDigits(items[0].juz)}`;
    let flow = "";
    for (const it of items) {
      if (it.isSurahStart) {
        flow += `<div class="m3d-surah-banner"><span>${it.surah.name}</span></div>`;
        if (it.surah.n !== 1 && it.surah.n !== 9) {
          flow += `<div class="m3d-bismillah">بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ</div>`;
        }
      }
      flow += `<span class="m3d-ayah" data-m3d-surah="${it.surah.n}" data-m3d-ayah="${it.ayah.n}">${it.text} <span class="m3d-num">﴿${toArabicDigits(it.ayah.n)}﴾</span></span> `;
    }
    const len = items.reduce((a, b) => a + b.text.length, 0);
    const densityClass = len > 620 ? "is-dense" : len < 220 ? "is-spacious" : "";

    return `
      <div class="m3d-frame">
        <div class="m3d-leaf-head">
          <span>${isRightLeaf ? hdrSurah : hdrJuz}</span>
          <span>${isRightLeaf ? hdrJuz : hdrSurah}</span>
        </div>
        <div class="m3d-leaf-body ${densityClass}">${flow}</div>
        <div class="m3d-leaf-foot">${toArabicDigits(pageNum)}</div>
      </div>
    `;
  }
}
