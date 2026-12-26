/**
 * Cross-platform GitHub Release Update Checker for Uns (Web / PWA / Android / Android TV).
 * Respects a 6-hour localStorage cache, handles offline gracefully, and only trusts
 * HTTPS URLs belonging to https://github.com/TITNsenpai/uns/.
 */

export const APP_VERSION = "2.6.0";
export const GITHUB_RELEASES_API =
  "https://api.github.com/repos/TITNsenpai/uns/releases/latest";
export const GITHUB_RELEASES_PAGE =
  "https://github.com/TITNsenpai/uns/releases/latest";

const TRUSTED_PREFIX = "https://github.com/TITNsenpai/uns/";
const CACHE_KEY = "uns_update_cache_v1";
const DISMISSED_KEY = "uns_dismissed_update_v1";
const CACHE_TTL_MS = 6 * 60 * 60 * 1000;

export function parseSemver(raw) {
  if (typeof raw !== "string") return null;
  const cleaned = raw.trim().replace(/^[vV]/, "").split(/[-+]/)[0].trim();
  if (!cleaned) return null;
  const parts = cleaned.split(".");
  if (parts.length < 2 || parts.length > 3) return null;
  const major = Number.parseInt(parts[0], 10);
  const minor = Number.parseInt(parts[1], 10);
  const patch = parts.length === 3 ? Number.parseInt(parts[2], 10) : 0;
  if (
    !Number.isInteger(major) ||
    !Number.isInteger(minor) ||
    !Number.isInteger(patch) ||
    major < 0 ||
    minor < 0 ||
    patch < 0 ||
    !/^\d+$/.test(parts[0]) ||
    !/^\d+$/.test(parts[1]) ||
    (parts.length === 3 && !/^\d+$/.test(parts[2]))
  ) {
    return null;
  }
  return [major, minor, patch];
}

export function isNewerVersion(current, candidate) {
  const c = parseSemver(current);
  const n = parseSemver(candidate);
  if (!c || !n) return false;
  for (let i = 0; i < 3; i += 1) {
    if (n[i] > c[i]) return true;
    if (n[i] < c[i]) return false;
  }
  return false;
}

export function isTrustedReleaseUrl(url) {
  return typeof url === "string" && url.startsWith(TRUSTED_PREFIX);
}

export function selectPlatformDownloadUrl(release, platform = "web") {
  const safeReleaseUrl = isTrustedReleaseUrl(release?.html_url)
    ? release.html_url
    : GITHUB_RELEASES_PAGE;
  const assets = Array.isArray(release?.assets) ? release.assets : [];

  const findAsset = (expectedName) =>
    assets.find(
      (a) =>
        typeof a?.name === "string" &&
        a.name.toLowerCase() === expectedName &&
        isTrustedReleaseUrl(a.browser_download_url)
    );

  if (platform === "mobile") {
    const apk = findAsset("uns-android-mobile.apk") || findAsset("uns-android-tv.apk");
    if (apk) return apk.browser_download_url;
  } else if (platform === "tablet") {
    const apk = findAsset("uns-android-tablet.apk") || findAsset("uns-android-mobile.apk");
    if (apk) return apk.browser_download_url;
  } else if (platform === "tv") {
    const apk = findAsset("uns-android-tv.apk");
    if (apk) return apk.browser_download_url;
  } else if (platform === "android") {
    const apk = findAsset("uns-android-mobile.apk") || findAsset("uns-android-tv.apk");
    if (apk) return apk.browser_download_url;
  } else if (platform === "linux") {
    const appImage = findAsset("uns-linux-x86_64.appimage") || findAsset("uns-linux-amd64.deb");
    if (appImage) return appImage.browser_download_url;
  } else if (platform === "windows") {
    const setup = findAsset("uns-setup-windows-x64.exe");
    if (setup) return setup.browser_download_url;
  }
  return safeReleaseUrl;
}

function summarizeReleaseBody(body) {
  if (typeof body !== "string" || !body.trim()) {
    return "تحسينات في الأداء وإصلاحات جديدة لتطبيق أُنس.";
  }
  for (const rawLine of body.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#") || line.startsWith("<!--")) continue;
    const stripped = line
      .replace(/^[-*•>\s]+/, "")
      .replace(/\*\*/g, "")
      .replace(/`/g, "")
      .trim();
    if (!stripped || stripped.startsWith("http")) continue;
    return stripped.length > 110 ? `${stripped.slice(0, 110)}…` : stripped;
  }
  return "تحسينات في الأداء وإصلاحات جديدة لتطبيق أُنس.";
}

export function parseReleasePayload(release, platform = "web", currentVersion = APP_VERSION) {
  if (!release || release.draft || release.prerelease) return null;
  const tagName = typeof release.tag_name === "string" ? release.tag_name.trim() : "";
  if (!isNewerVersion(currentVersion, tagName)) return null;
  const version = tagName.replace(/^[vV]/, "");
  const releaseUrl = isTrustedReleaseUrl(release.html_url)
    ? release.html_url
    : GITHUB_RELEASES_PAGE;
  const downloadUrl = selectPlatformDownloadUrl(release, platform);
  return {
    version,
    tagName,
    title:
      typeof release.name === "string" && release.name.trim()
        ? release.name.trim()
        : `أُنس ${tagName}`,
    notesSummary: summarizeReleaseBody(release.body),
    downloadUrl,
    releaseUrl,
    publishedAt: typeof release.published_at === "string" ? release.published_at : "",
  };
}

export function isUpdateDismissed(version) {
  try {
    return window.localStorage?.getItem(DISMISSED_KEY) === String(version || "");
  } catch {
    return false;
  }
}

export function dismissUpdateVersion(version) {
  try {
    if (version) {
      window.localStorage?.setItem(DISMISSED_KEY, String(version));
    }
  } catch {
    // ignore storage errors
  }
}

export function clearDismissedUpdate() {
  try {
    window.localStorage?.removeItem(DISMISSED_KEY);
  } catch {
    // ignore storage errors
  }
}

function readCachedPayload() {
  try {
    const raw = window.localStorage?.getItem(CACHE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed.checkedAt !== "number" || !parsed.payload) {
      return null;
    }
    if (Date.now() - parsed.checkedAt < CACHE_TTL_MS) {
      return parsed.payload;
    }
    return null;
  } catch {
    return null;
  }
}

function writeCachedPayload(payload) {
  try {
    window.localStorage?.setItem(
      CACHE_KEY,
      JSON.stringify({ checkedAt: Date.now(), payload })
    );
  } catch {
    // ignore storage quota errors
  }
}

export async function checkForAppUpdate({ force = false, platform = "web" } = {}) {
  if (!force) {
    const cached = readCachedPayload();
    if (cached) {
      return {
        ok: true,
        fromCache: true,
        update: parseReleasePayload(cached, platform),
      };
    }
  }

  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 12000);
  try {
    const res = await fetch(GITHUB_RELEASES_API, {
      method: "GET",
      headers: { Accept: "application/vnd.github+json" },
      signal: controller.signal,
      cache: "no-store",
    });
    if (!res.ok) {
      return { ok: false, error: `HTTP ${res.status}`, update: null };
    }
    const payload = await res.json();
    writeCachedPayload(payload);
    return {
      ok: true,
      fromCache: false,
      update: parseReleasePayload(payload, platform),
    };
  } catch (err) {
    return { ok: false, error: String(err?.message || err), update: null };
  } finally {
    clearTimeout(timer);
  }
}
