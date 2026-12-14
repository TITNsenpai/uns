const CACHE_NAME = "uns-offline-v2.2.0";
const CORE_ASSETS = [
  "./index.html",
  "./manifest.json",
  "./data/quran.json",
  "./css/vars.css",
  "./css/glass.css",
  "./css/layout.css",
  "./css/sidebar.css",
  "./css/reader.css",
  "./css/player.css",
  "./css/features.css",
  "./css/themes.css",
  "./css/mushaf3d.css",
  "./css/responsive_tv.css",
  "./js/main.js",
  "./js/mushaf3d.js",
  "./js/tv_remote.js",
  "./js/audio_player.js",
  "./js/reciters.js",
  "./js/quran_data.js",
  "./js/state.js",
  "./js/ambient.js",
  "./js/backgrounds.js",
  "./js/prayer_times.js",
  "./js/hifz.js",
  "./js/khatma.js",
  "./js/radio.js"
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(CORE_ASSETS)).then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
    ).then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  if (url.origin !== self.location.origin) return;
  event.respondWith(
    caches.match(event.request).then((hit) => hit || fetch(event.request))
  );
});
