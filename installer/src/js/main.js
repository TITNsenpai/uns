/**
 * Uns Installer & Uninstaller Controller (v2.2.0)
 * Restores the animated 3D Illuminated Book, Coverflow Reciters, WebGL2 Liquid Glass & SFX,
 * enhanced with custom folder picker, live extraction telemetry & backdrop switcher.
 */

import { AnimatedBookStage } from "./book.js";
import { initInstallerWebGLGlass } from "./webgl_glass.js";
import { installerSfx } from "./sfx.js";

const invoke = window.__TAURI__?.core?.invoke;
const listen = window.__TAURI__?.event?.listen;

const INSTALL_STEPS = [
  "تهيئة بيئة التشغيل والمجلدات",
  "تثبيت المحرك والمشاهد الحية (١٣٦+)",
  "إنشاء الاختصارات وتسجيل النظام",
  "التحقق والجاهزية النهائية",
];

const UNINSTALL_STEPS = [
  "إغلاق أي جلسة نشطة للبرنامج",
  "إزالة الاختصارات وتسجيل النظام",
  "حذف ملفات «أُنس» المثبتة",
  "اكتمال التنظيف النهائي",
];

const book = new AnimatedBookStage();
let mode = "install";
let isFinishedUninstall = false;
let currentInstallDir = "";
let isOceanScene = false;
let launchInFlight = false;
let closeRequested = false;

const el = (id) => document.getElementById(id);

function toArDigits(value) {
  return String(value).replace(/\d/g, (d) => "٠١٢٣٤٥٦٧٨٩"[Number(d)]);
}

function setProgress(pct, text) {
  document.documentElement.style.setProperty("--progress-pct", `${pct}%`);
  el("progress-percent").textContent = `${toArDigits(Math.round(pct))}٪`;
  el("step-status-text").textContent = text;
}

function showView(viewId) {
  for (const id of ["view-welcome", "view-progress", "view-done"]) {
    el(id).classList.toggle("hidden", id !== viewId);
  }
}

function renderStepsLabels(labels) {
  const items = el("steps-list").querySelectorAll(".step-item");
  items.forEach((item, idx) => {
    item.classList.remove("active", "done");
    const spans = item.querySelectorAll("span");
    if (spans[1] && labels[idx]) {
      spans[1].textContent = labels[idx];
    }
  });
}

function markStepState(step, stateName) {
  const item = el("steps-list").querySelector(`[data-step="${step}"]`);
  if (!item) return;
  item.classList.remove("active", "done");
  if (stateName) item.classList.add(stateName);
}

function updateFreeSpaceBadge(gb) {
  const badge = el("free-space-chip");
  if (!badge) return;
  if (typeof gb === "number" && gb > 0) {
    badge.textContent = `${toArDigits(gb.toFixed(1))} ج.ب متاحة`;
    badge.classList.remove("hidden");
  } else {
    badge.classList.add("hidden");
  }
}

async function triggerOpenInstalledApp() {
  if (launchInFlight) return;
  launchInFlight = true;
  const openBtn = el("open-now-btn");
  const finishBtn = el("finish-close-btn");
  if (openBtn) openBtn.disabled = true;
  if (finishBtn) finishBtn.disabled = true;
  try {
    el("installer-card").classList.add("is-dissolving");
    await book.playZoomOpenFinale();
    if (invoke) {
      await invoke("launch_installed_app", { installDir: currentInstallDir || null });
    } else {
      launchInFlight = false;
      if (openBtn) openBtn.disabled = false;
      if (finishBtn) finishBtn.disabled = false;
    }
  } catch (err) {
    launchInFlight = false;
    if (openBtn) openBtn.disabled = false;
    if (finishBtn) finishBtn.disabled = false;
    throw err;
  }
}

async function runInstallFlow() {
  renderStepsLabels(INSTALL_STEPS);
  showView("view-progress");
  book.reset();
  setProgress(5, "بدء التثبيت");

  const options = {
    installDir: currentInstallDir || null,
    desktopShortcut: el("opt-desktop").checked,
    startMenuShortcut: el("opt-startmenu").checked,
  };

  for (let step = 1; step <= 4; step += 1) {
    markStepState(step, "active");
    setProgress(step * 25 - 14, INSTALL_STEPS[step - 1]);

    if (invoke) {
      await invoke("execute_install_step", { step, options });
    }

    book.flipToStep(step);
    installerSfx.stepTone(step);
    markStepState(step, "done");
    setProgress(step * 25, INSTALL_STEPS[step - 1]);
    await new Promise((r) => setTimeout(r, 620));
  }

  isFinishedUninstall = false;
  closeRequested = false;
  el("open-now-btn").classList.remove("hidden");
  el("done-message").textContent = "تم تثبيت «أُنس» بنجاح — جاري فتح البرنامج الآن";
  installerSfx.complete();
  showView("view-done");

  if (invoke && !closeRequested) {
    await new Promise((r) => setTimeout(r, 650));
    if (closeRequested || launchInFlight) return;
    try {
      await triggerOpenInstalledApp();
    } catch (err) {
      console.warn("Auto-launch fallback:", err);
      el("installer-card").classList.remove("is-dissolving");
      el("done-message").textContent =
        "تم تثبيت «أُنس» بنجاح، اضغط «افتح أُنس الآن» للتشغيل.";
    }
  }
}

async function runUninstallFlow() {
  renderStepsLabels(UNINSTALL_STEPS);
  showView("view-progress");
  book.flipToStep(4);
  setProgress(5, "بدء إلغاء التثبيت");

  const removeUserData = el("opt-remove-data").checked;

  for (let step = 1; step <= 4; step += 1) {
    markStepState(step, "active");
    setProgress(step * 25 - 12, UNINSTALL_STEPS[step - 1]);

    if (invoke) {
      await invoke("execute_uninstall_step", {
        step,
        installDir: currentInstallDir || null,
        removeUserData,
      });
    }

    book.flipToStep(4 - step);
    installerSfx.stepTone(step);
    markStepState(step, "done");
    setProgress(step * 25, UNINSTALL_STEPS[step - 1]);
    await new Promise((r) => setTimeout(r, 540));
  }

  isFinishedUninstall = true;
  el("open-now-btn").classList.add("hidden");
  el("done-message").textContent = "تم إلغاء تثبيت «أُنس» وإزالة الاختصارات بنجاح.";
  installerSfx.complete();
  showView("view-done");
}

function configureInitialMode(info) {
  mode = info.mode;
  currentInstallDir = info.installDir || "";
  el("install-path-chip").textContent = currentInstallDir || "%LOCALAPPDATA%\\Uns";
  updateFreeSpaceBadge(info.freeSpaceGb);

  if (mode === "uninstall") {
    el("installer-title").textContent = "إلغاء تثبيت أُنس";
    el("installer-subtitle").textContent = "إزالة التطبيق واختصاراته من جهازك";
    el("path-picker-bar").classList.add("hidden");
    el("install-options-box").classList.add("hidden");
    el("uninstall-options-box").classList.remove("hidden");
    el("switch-uninstall-btn").classList.add("hidden");
    el("back-to-install-btn").classList.remove("hidden");
    el("start-action-btn").textContent = "تأكيد إلغاء التثبيت";
    el("start-action-btn").classList.add("glass-btn-danger");
    el("start-action-btn").classList.remove("glass-btn-primary");
    book.flipToStep(4);
  } else if (mode === "already_installed") {
    el("installer-title").textContent = "تحديث وإدارة أُنس";
    el("installer-subtitle").textContent = "مثبّت حاليًا — يمكنك التحديث للإصدار ٢.٢.٠ أو تغيير المسار";
    el("path-picker-bar").classList.remove("hidden");
    el("install-options-box").classList.remove("hidden");
    el("uninstall-options-box").classList.add("hidden");
    el("back-to-install-btn").classList.add("hidden");
    el("start-action-btn").textContent = "تحديث وإعادة التثبيت";
    el("start-action-btn").classList.add("glass-btn-primary");
    el("start-action-btn").classList.remove("glass-btn-danger");
    el("switch-uninstall-btn").classList.remove("hidden");
  } else {
    el("installer-title").textContent = "تثبيت أُنس";
    el("installer-subtitle").textContent = "تطبيق سطح مكتب للاستماع للقرآن الكريم وقراءته بهدوء";
    el("path-picker-bar").classList.remove("hidden");
    el("install-options-box").classList.remove("hidden");
    el("uninstall-options-box").classList.add("hidden");
    el("back-to-install-btn").classList.add("hidden");
    el("start-action-btn").textContent = "ابدأ التثبيت الآن";
    el("start-action-btn").classList.add("glass-btn-primary");
    el("start-action-btn").classList.remove("glass-btn-danger");
    el("switch-uninstall-btn").classList.add("hidden");
  }
}

async function bootstrap() {
  let info = {
    mode: "install",
    installDir: "%LOCALAPPDATA%\\Uns",
    isInstalled: false,
    version: "2.2.0",
    freeSpaceGb: 0,
  };

  if (invoke) {
    try {
      info = await invoke("get_installer_info");
    } catch (err) {
      console.warn("Could not query installer info:", err);
    }
  }

  configureInitialMode(info);
  book.startAmbientReciterCycle();

  if (listen) {
    listen("install-progress", (ev) => {
      const payload = ev?.payload;
      if (payload && typeof payload.pct === "number" && payload.detail) {
        setProgress(payload.pct, payload.detail);
      }
    });
  }

  el("pick-folder-btn")?.addEventListener("click", async () => {
    if (!invoke) return;
    try {
      const picked = await invoke("pick_install_folder");
      if (picked) {
        configureInitialMode({
          mode: picked.isInstalled ? "already_installed" : "install",
          installDir: picked.installDir,
          isInstalled: picked.isInstalled,
          version: info.version,
          freeSpaceGb: picked.freeSpaceGb,
        });
        installerSfx.tap();
      }
    } catch (err) {
      console.warn("Folder pick failed:", err);
    }
  });

  el("start-action-btn").addEventListener("click", async () => {
    try {
      if (mode === "uninstall") {
        await runUninstallFlow();
      } else {
        await runInstallFlow();
      }
    } catch (err) {
      el("step-status-text").textContent = `حدث خطأ: ${err}`;
    }
  });

  el("switch-uninstall-btn").addEventListener("click", () => {
    configureInitialMode({ ...info, installDir: currentInstallDir, mode: "uninstall" });
  });

  el("back-to-install-btn").addEventListener("click", () => {
    configureInitialMode({ ...info, installDir: currentInstallDir, mode: info.isInstalled ? "already_installed" : "install" });
  });

  el("open-now-btn").addEventListener("click", async () => {
    if (launchInFlight) return;
    try {
      await triggerOpenInstalledApp();
    } catch (err) {
      el("installer-card").classList.remove("is-dissolving");
      el("done-message").textContent = `تعذر تشغيل البرنامج تلقائيًا: ${err}`;
    }
  });

  const closeHandler = () => {
    if (launchInFlight) return;
    closeRequested = true;
    if (invoke) {
      invoke("close_installer", { afterUninstall: isFinishedUninstall });
    }
  };
  el("cancel-btn").addEventListener("click", closeHandler);
  el("finish-close-btn").addEventListener("click", closeHandler);
  el("close-win-btn")?.addEventListener("click", closeHandler);
  el("min-win-btn")?.addEventListener("click", () => {
    if (invoke) invoke("minimize_installer");
  });

  el("topbar-drag")?.addEventListener("mousedown", (e) => {
    if (e.button === 0 && !e.target.closest("button") && invoke) {
      invoke("drag_installer_window");
    }
  });

  el("scene-toggle-btn")?.addEventListener("click", () => {
    isOceanScene = !isOceanScene;
    const img = el("app-bg-img");
    if (img) {
      img.src = isOceanScene ? "assets/backgrounds/ocean.jpg" : "assets/backgrounds/nebula.jpg";
    }
    el("scene-toggle-label").textContent = isOceanScene ? "أعماق المحيط" : "سديم الكون";
    installerSfx.toggle(isOceanScene);
  });

  // Expose preview hook for screenshot verification
  window.__unsInstallerPreview = (targetMode, targetView) => {
    configureInitialMode({
      mode: targetMode || "install",
      installDir: "C:\\Users\\Asus\\AppData\\Local\\Uns",
      isInstalled: targetMode === "already_installed",
      version: "2.2.0",
      freeSpaceGb: 142.8,
    });
    if (targetView === "progress") {
      renderStepsLabels(INSTALL_STEPS);
      showView("view-progress");
      markStepState(1, "done");
      markStepState(2, "active");
      setProgress(54, "تثبيت المشاهد الحية والصوتيات (٧٤ / ١٣٦)");
      book.flipToStep(2);
    } else if (targetView === "done") {
      book.flipToStep(4);
      el("done-message").textContent =
        "تم تثبيت «أُنس» بنجاح، الصفحات مضيئة والمشاهد الحية جاهزة للتلاوة والتدبّر.";
      showView("view-done");
    } else {
      showView("view-welcome");
    }
  };
}

document.addEventListener("DOMContentLoaded", () => {
  initInstallerWebGLGlass();

  const sfxBtn = el("installer-sfx-btn");
  sfxBtn?.addEventListener("click", () => {
    const next = !installerSfx.enabled;
    installerSfx.setEnabled(next);
    sfxBtn.classList.toggle("is-muted", !next);
    sfxBtn.setAttribute("aria-pressed", next ? "false" : "true");
    sfxBtn.querySelector(".sfx-icon-on")?.classList.toggle("hidden", !next);
    sfxBtn.querySelector(".sfx-icon-off")?.classList.toggle("hidden", next);
    if (next) installerSfx.toggle(true);
  });

  document.addEventListener("click", (e) => {
    if (e.target.closest("#installer-sfx-btn, #open-now-btn, #scene-toggle-btn, #close-win-btn, #min-win-btn")) return;
    if (e.target.closest("button")) {
      installerSfx.tap();
    }
  });
  document.addEventListener("change", (e) => {
    if (e.target?.type === "checkbox") {
      installerSfx.toggle(Boolean(e.target.checked));
    }
  });

  bootstrap();
});
