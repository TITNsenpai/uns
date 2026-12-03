/**
 * Uns Installer & Uninstaller Controller
 */

import { AnimatedBookStage } from "./book.js";
import { initInstallerWebGLGlass } from "./webgl_glass.js";
import { installerSfx } from "./sfx.js";

const invoke = window.__TAURI__?.core?.invoke;

const INSTALL_STEPS = [
  "تهيئة بيئة التشغيل",
  "نسخ ملفات «أُنس» الأساسية",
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

const el = (id) => document.getElementById(id);

function setProgress(pct, text) {
  document.documentElement.style.setProperty("--progress-pct", `${pct}%`);
  el("progress-percent").textContent = `${pct}%`;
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

async function runInstallFlow() {
  renderStepsLabels(INSTALL_STEPS);
  showView("view-progress");
  book.reset();
  setProgress(5, "بدء التثبيت...");

  const options = {
    desktopShortcut: el("opt-desktop").checked,
    startMenuShortcut: el("opt-startmenu").checked,
  };

  for (let step = 1; step <= 4; step += 1) {
    markStepState(step, "active");
    setProgress(step * 25 - 12, INSTALL_STEPS[step - 1]);

    if (invoke) {
      await invoke("execute_install_step", { step, options });
    }

    // Flip a blank page & brighten illumination for every completed step
    book.flipToStep(step);
    installerSfx.stepTone(step);
    markStepState(step, "done");
    setProgress(step * 25, INSTALL_STEPS[step - 1]);
    await new Promise((r) => setTimeout(r, 760));
  }

  isFinishedUninstall = false;
  el("open-now-btn").classList.remove("hidden");
  el("done-message").textContent =
    "تم تثبيت «أُنس» بنجاح، الصفحات مضيئة وجاهزة للتلاوة والتدبّر.";
  installerSfx.complete();
  showView("view-done");
}

async function runUninstallFlow() {
  renderStepsLabels(UNINSTALL_STEPS);
  showView("view-progress");
  book.flipToStep(4);
  setProgress(5, "بدء إلغاء التثبيت...");

  const removeUserData = el("opt-remove-data").checked;

  for (let step = 1; step <= 4; step += 1) {
    markStepState(step, "active");
    setProgress(step * 25 - 12, UNINSTALL_STEPS[step - 1]);

    if (invoke) {
      await invoke("execute_uninstall_step", { step, removeUserData });
    }

    book.flipToStep(4 - step);
    installerSfx.stepTone(step);
    markStepState(step, "done");
    setProgress(step * 25, UNINSTALL_STEPS[step - 1]);
    await new Promise((r) => setTimeout(r, 650));
  }

  isFinishedUninstall = true;
  el("open-now-btn").classList.add("hidden");
  el("done-message").textContent = "تم إلغاء تثبيت «أُنس» وإزالة الاختصارات بنجاح.";
  installerSfx.complete();
  showView("view-done");
}

function configureInitialMode(info) {
  mode = info.mode;
  el("install-path-chip").textContent = info.installDir;

  if (mode === "uninstall") {
    el("installer-title").textContent = "إلغاء تثبيت أُنس";
    el("installer-subtitle").textContent = "إزالة التطبيق واختصاراته من جهازك";
    el("install-options-box").classList.add("hidden");
    el("uninstall-options-box").classList.remove("hidden");
    el("start-action-btn").textContent = "تأكيد إلغاء التثبيت";
    el("start-action-btn").classList.add("glass-btn-danger");
    el("start-action-btn").classList.remove("glass-btn-primary");
    book.flipToStep(4);
  } else if (mode === "already_installed") {
    el("installer-title").textContent = "أُنس مثبت بالفعل";
    el("installer-subtitle").textContent = "يمكنك إعادة التثبيت للتحديث أو إلغاء التثبيت";
    el("start-action-btn").textContent = "إعادة التثبيت";
    el("switch-uninstall-btn").classList.remove("hidden");
  }
}

async function bootstrap() {
  let info = {
    mode: "install",
    installDir: "%LOCALAPPDATA%\\Uns",
    isInstalled: false,
    version: "2.0.1",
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
    mode = "uninstall";
    el("switch-uninstall-btn").classList.add("hidden");
    configureInitialMode({ ...info, mode: "uninstall" });
  });

  el("open-now-btn").addEventListener("click", async () => {
    el("installer-card").classList.add("is-dissolving");
    await book.playZoomOpenFinale();
    if (invoke) {
      await invoke("launch_installed_app");
    }
  });

  const closeHandler = () => {
    if (invoke) {
      invoke("close_installer", { afterUninstall: isFinishedUninstall });
    }
  };
  el("cancel-btn").addEventListener("click", closeHandler);
  el("finish-close-btn").addEventListener("click", closeHandler);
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
    if (e.target.closest("#installer-sfx-btn, #open-now-btn")) return;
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
