// Notificaciones. El teléfono no deja nada encendido: Android despierta la app solo para mostrarlas.
"use strict";

const hayAvisos = "Notification" in window && "PushManager" in window && "serviceWorker" in navigator;
const aBytes = (b64) => Uint8Array.from(atob(b64.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));
let activando = false;

/** Le da a la Raspberry la dirección de este teléfono. Con `null`, deja de avisarle. */
async function mandarAvisos(s) {
  const j = s && s.toJSON();
  const r = await pedir("avisos", j ? { direccion: j.endpoint, llave: j.keys.p256dh, secreto: j.keys.auth } : {});
  if (!r.ok) throw new Error(r.status);
  copia.datos.avisos.activo = j ? j.endpoint : "";
  guardar("copia", copia);
}

/** Solo por un toque: el navegador lo exige. */
async function activarAvisos() {
  if (activando) return;
  if (sinRed()) return avisar("Error de red. Espera a que vuelva la conexión.");
  activando = true;
  pintar();
  let texto = "Notificaciones activadas";
  try {
    if ((await Notification.requestPermission()) !== "granted") texto = "";
    else {
      const g = await navigator.serviceWorker.ready;
      const clave = aBytes(copia.datos.avisos.clave);
      // Una suscripción con otra clave ya no sirve.
      const previa = await g.pushManager.getSubscription();
      if (previa) await previa.unsubscribe();
      await mandarAvisos(await g.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: clave }));
    }
  } catch (_) {
    texto = "No se pudieron activar. Vuelve a intentarlo.";
  }
  activando = false;
  pintar();
  if (texto) avisar(texto);
}

async function quitarAvisos() {
  if (sinRed()) return avisar("Error de red. Espera a que vuelva la conexión.");
  try {
    await mandarAvisos(null);
    const s = await (await navigator.serviceWorker.ready).pushManager.getSubscription();
    if (s) await s.unsubscribe();
    avisar("Notificaciones desactivadas");
  } catch (_) {
    avisar("No se pudieron desactivar. Vuelve a intentarlo.");
  }
  pintar();
}

/** Al abrir: si el navegador cambió la dirección de este teléfono, la Raspberry recibe la nueva. */
async function revisarAvisos() {
  if (!hayAvisos || Notification.permission !== "granted" || !copia || !copia.datos.avisos.activo) return;
  try {
    const s = await (await navigator.serviceWorker.ready).pushManager.getSubscription();
    if (s && s.endpoint !== copia.datos.avisos.activo) await mandarAvisos(s);
    else if (!s) {
      copia.datos.avisos.activo = "";
      await mandarAvisos(null);
    }
  } catch (_) {
    // Se revisa otra vez la próxima que se abra.
  }
}

const estadoAvisos = (d) => (!hayAvisos ? "Este navegador no las permite" : Notification.permission === "denied" ? "Bloqueadas en Android" : d.avisos.activo && Notification.permission === "granted" ? "Activadas" : "Desactivadas");

/** En Hoy, una sola vez, hasta que se activen o se diga que no. */
function invitarAvisos(d) {
  if (!hayAvisos || Notification.permission !== "default" || d.avisos.activo || guardado("sinAvisos", false)) return null;
  return h(
    "section.bloque",
    null,
    h("p.titulo", null, "Recibe aquí tus avisos"),
    h("p.dato", null, "Los 3 resúmenes del día, tus cobros y lo urgente, aunque la app esté cerrada."),
    h("div.botones", null, h("button.boton.principal", { onclick: activarAvisos, disabled: activando }, activando ? "Activando…" : "Activar"), h("button.boton", { onclick: () => (guardar("sinAvisos", true), pintar(), avisar("Puedes activarlas después en Más")) }, "Ahora no")),
  );
}

function notificaciones(d) {
  const estado = estadoAvisos(d);
  const si = estado === "Activadas";
  return [
    h(
      "section.bloque",
      null,
      h("p.titulo", null, estado),
      h("p.dato", null, estado === "Bloqueadas en Android" ? "En Android abre Ajustes, Aplicaciones, Pendientes, Notificaciones, y permítelas. Luego regresa aquí." : "Te llegan los 3 resúmenes del día, tus cobros, los correos urgentes y las fallas de la Raspberry, con sus montos."),
      hayAvisos && Notification.permission !== "denied" && h("div.botones", null, si ? h("button.boton", { onclick: quitarAvisos }, "Desactivar") : h("button.boton.principal", { onclick: activarAvisos, disabled: activando }, activando ? "Activando…" : "Activar")),
    ),
    h("p.dato", null, "Si no llegan con la pantalla apagada: en Android abre Ajustes, Batería, Inicio de aplicaciones, busca Chrome, quita la gestión automática y permite la actividad en segundo plano."),
  ];
}
