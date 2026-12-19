// ! Only the "no connection" screen is cached: everything else comes from the network, never old or private data.
const CACHE = "offline";
// ! Resolved against the script's own scope, not root-absolute: the dashboard may be served
// under a path prefix unknown at build time (a reverse proxy's sub-path, or Home Assistant's
// ingress path), and `self.registration.scope` already reflects that directory, since main.ts
// registers this file with a relative `scriptURL`.
const scoped = (name) => new URL(name, self.registration.scope).pathname;
const OFFLINE_PAGE = scoped("offline.html");
const KEPT = [
  OFFLINE_PAGE,
  scoped("offline.js"),
  scoped("offline-texts.js"),
  scoped("app-mark.svg"),
  scoped("favicon.png"),
];

// ! 502-504: a reverse proxy answering for a server that is down.
const PROXY_DOWN = new Set([502, 503, 504]);

const keep = () => caches.open(CACHE).then((cache) => cache.addAll(KEPT));

self.addEventListener("install", (event) => {
  event.waitUntil(keep().then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(self.clients.claim());
});

self.addEventListener("fetch", (event) => {
  const { request } = event;

  if (request.method !== "GET") {
    return;
  }

  if (request.mode === "navigate") {
    const offline = () => caches.match(OFFLINE_PAGE);

    event.respondWith(
      fetch(request)
        .then((response) => {
          if (PROXY_DOWN.has(response.status)) {
            return offline().then((page) => page ?? response);
          }

          event.waitUntil(keep().catch(() => {}));

          return response;
        })
        .catch(() => offline()),
    );

    return;
  }

  const path = new URL(request.url).pathname;

  if (KEPT.includes(path)) {
    event.respondWith(fetch(request).catch(() => caches.match(path)));
  }
});

// ! A browser notification the dashboard showed through this worker: a click brings the dashboard
// back, or opens it when no tab of it is left.
self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients
      .matchAll({ type: "window", includeUncontrolled: true })
      .then((tabs) => tabs[0]?.focus() ?? self.clients.openWindow(self.registration.scope)),
  );
});
