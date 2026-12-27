// Guarda la página en el teléfono: abre al instante y sin conexión. La versión la pone el motor.
const VERSION = "pendientes-{version}";
const PAGINA = ["./", "app.js", "avisos.js", "presupuesto.js", "estilo.css", "manifest.webmanifest", "onest.woff2", "icono-192.png"];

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

// Un aviso de la Raspberry. Llega cifrado y el navegador lo descifra; con el mismo id reemplaza al anterior.
self.addEventListener("push", (e) => {
  let a = {};
  try {
    a = e.data.json();
  } catch (_) {
    // Sin texto que leer, se avisa igual: el navegador exige mostrar algo.
  }
  e.waitUntil(self.registration.showNotification(a.titulo || "Pendientes", { body: a.cuerpo || "Hay algo nuevo.", tag: a.id || "pendientes", icon: "icono-192.png", lang: "es-MX" }));
});

// Al tocarlo se abre el resumen completo, en la app si ya estaba abierta.
self.addEventListener("notificationclick", (e) => {
  e.notification.close();
  e.waitUntil(
    self.clients.matchAll({ type: "window" }).then((v) => {
      const app = v.find((c) => new URL(c.url).pathname === new URL(self.registration.scope).pathname);
      if (!app) return self.clients.openWindow("./#resumen");
      app.postMessage("resumen");
      return app.focus();
    }),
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
