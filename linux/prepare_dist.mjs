import { cp, mkdir, readFile, rm, writeFile, readdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");
const SRC = path.join(ROOT, "src");
const DIST = path.join(HERE, "dist");

async function copyFiltered(srcDir, dstDir) {
  await mkdir(dstDir, { recursive: true });
  const entries = await readdir(srcDir, { withFileTypes: true });
  for (const ent of entries) {
    const full = path.join(srcDir, ent.name);
    const rel = path.relative(SRC, full).replaceAll("\\", "/");
    // Exclude Windows-only Dynamic Island and other platform stylesheets
    if (rel === "notch.html" || rel === "css/notch.css" || rel === "js/notch.js" || rel === "css/responsive_tv.css") {
      continue;
    }
    if (rel.startsWith("css/targets/") && rel !== "css/targets/linux.css") {
      continue;
    }
    const out = path.join(dstDir, ent.name);
    if (ent.isDirectory()) {
      await copyFiltered(full, out);
    } else {
      await cp(full, out);
    }
  }
}

await rm(DIST, { recursive: true, force: true });
await copyFiltered(SRC, DIST);

const indexPath = path.join(DIST, "index.html");
const html = await readFile(indexPath, "utf8");
const inject = `    <script>
      window.__UNS_TARGET__ = "linux";
      document.documentElement.dataset.appTarget = "linux";
      document.documentElement.dataset.deviceClass = "desktop";
      document.documentElement.dataset.platform = "linux";
      document.documentElement.dataset.os = "linux";
      document.documentElement.classList.add("is-non-desktop-app");
    </script>
    <link rel="stylesheet" href="css/targets/linux.css" />`;

if (!/<link\s+rel="stylesheet"\s+href="css\/responsive_tv\.css"\s*\/?>/.test(html)) {
  throw new Error("Could not locate css/responsive_tv.css in src/index.html");
}
const patched = html.replace(/<link\s+rel="stylesheet"\s+href="css\/responsive_tv\.css"\s*\/?>/, inject);
await writeFile(indexPath, patched, "utf8");
console.log(`Prepared Linux frontend dist -> ${DIST}`);
