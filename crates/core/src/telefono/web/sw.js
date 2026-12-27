// Guarda la página en el teléfono: abre al instante y sin conexión. La versión la pone el motor.
const VERSION = "pendientes-{version}";
const PAGINA = ["./", "app.js", "presupuesto.js", "estilo.css", "manifest.webmanifest", "onest.woff2", "icono-192.png"];

self.addEventListener("install", (e) => {
  // reload: directo de la Raspberry, sin copias viejas del navegador.
  const pedir = PAGINA.map((r) => new Request(r, { cache: "reload" }));
  e.waitUntil(caches.open(VERSION).then((c) => c.addAll(pedir)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches
      .keys()
      .then((k) => Promise.all(k.filter((x) => x !== VERSION).map((x) => caches.delete(x))))
      .then(() => self.clients.claim()),
  );
});

// Los datos nunca pasan por aquí: los pide y los guarda la página.
self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET" || e.request.headers.has("X-Pendientes")) return;
  e.respondWith(
    caches.match(e.request, { ignoreSearch: true }).catch(() => null).then((r) => r || fetch(e.request))
      // Si se va la red al abrir el dashboard, se regresa a la app en vez de la página de error.
      .catch((x) => (e.request.mode === "navigate" ? Response.redirect(self.registration.scope) : Promise.reject(x))),
  );
});
