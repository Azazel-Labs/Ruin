// Keeps the guide's files, so that it opens with no network, and at once: the glasses' link is slow. `build.mjs` puts the
// files' own sum in place of VERSION, so a new build is another cache.
const CACHE = "stargazer-VERSION";
const FILES = ["./", "main.js", "stargazer.js", "stargazer_bg.wasm"];

addEventListener("install", (e) => e.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(FILES))));
addEventListener("activate", (e) =>
  e.waitUntil(caches.keys().then((all) => Promise.all(all.filter((c) => c !== CACHE).map((c) => caches.delete(c))))));
addEventListener("fetch", (e) => e.respondWith(caches.match(e.request).then((kept) => kept ?? fetch(e.request))));
