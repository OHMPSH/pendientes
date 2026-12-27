// Pendientes en el teléfono. Una sola página, sin librerías. Muestra al instante la última copia
// guardada y luego pide lo nuevo. Sin conexión avisa y espera: solo se consulta lo guardado.
"use strict";

// --- Piezas -----------------------------------------------------------------------------------

/** Crea un elemento. Todo texto entra como texto, nunca como HTML: los correos los escriben otros. */
function h(que, datos, ...hijos) {
  const [etiqueta, ...clases] = que.split(".");
  const e = document.createElement(etiqueta || "div");
  if (clases.length) e.className = clases.join(" ");
  for (const [k, v] of Object.entries(datos || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...hijos.flat().filter((x) => x !== null && x !== undefined && x !== false && x !== ""));
  return e;
}

const TRAZOS = {
  hoy: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.5v2M12 19.5v2M4.6 4.6 6 6M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4",
  pendientes: "M9 6.5h11M9 12h11M9 17.5h11M4 6l1.2 1.2L7.5 5M4 11.5l1.2 1.2 2.3-2.2M4.5 17.5h2",
  calendario: "M5 6h14v13H5zM5 10h14M9 4v4M15 4v4",
  mail: "M4 6.5h16v11H4zM4.5 7l7.5 6 7.5-6",
  puntos: "M5.5 12h.01M12 12h.01M18.5 12h.01",
  rutina: "M4 12a8 8 0 0 1 13.7-5.6L20 8.5M20 4v4.5h-4.5M20 12a8 8 0 0 1-13.7 5.6L4 15.5M4 20v-4.5h4.5",
  deseos: "M12 4l2.4 5 5.4.7-4 3.7 1 5.4L12 16.2l-4.8 2.6 1-5.4-4-3.7 5.4-.7z",
  postulaciones: "M4 8h16v11H4zM9 8V5h6v3M4 13h16",
  presupuesto: "M4 7h16v11H4zM4 7l11-3v3M15.5 12.5h.01",
  mas: "M12 5v14M5 12h14",
  check: "M5 12.5l5 5 9-10",
  derecha: "M9.5 6l6 6-6 6",
  notificaciones: "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15zM10 20.5h4",
  raspberry: "M7 7h10v10H7zM10.5 10.5h3v3h-3zM9.5 7V4M14.5 7V4M9.5 20v-3M14.5 20v-3M7 9.5H4M7 14.5H4M20 9.5h-3M20 14.5h-3",
  izquierda: "M14.5 6l-6 6 6 6",
};
function icono(nombre, tam = 24) {
  const ns = "http://www.w3.org/2000/svg";
  const s = document.createElementNS(ns, "svg");
  const p = document.createElementNS(ns, "path");
  s.setAttribute("viewBox", "0 0 24 24");
  s.setAttribute("width", tam);
  s.setAttribute("height", tam);
  s.setAttribute("aria-hidden", "true");
  p.setAttribute("d", TRAZOS[nombre]);
  s.append(p);
  return s;
}

// --- Fechas y texto ---------------------------------------------------------------------------

const formato = (o) => new Intl.DateTimeFormat("es-MX", o);
const F_LARGA = formato({ weekday: "long", day: "numeric", month: "long" });
const F_CORTA = formato({ day: "numeric", month: "short" });
const F_HORA = formato({ hour: "numeric", minute: "2-digit" });
const pesos = (decimales) => new Intl.NumberFormat("es-MX", { style: "currency", currency: "MXN", minimumFractionDigits: decimales, maximumFractionDigits: decimales });
const F_PESOS = pesos(0);
const F_CENTAVOS = pesos(2);
/** "$350" o "$99.50". */
const dinero = (centavos) => (centavos % 100 ? F_CENTAVOS : F_PESOS).format(centavos / 100);
const dos = (n) => String(n).padStart(2, "0");
const diaLocal = (d = new Date()) => `${d.getFullYear()}-${dos(d.getMonth() + 1)}-${dos(d.getDate())}`;
const mediodia = (dia) => new Date(`${dia}T12:00:00`);
const mayuscula = (t) => t.charAt(0).toUpperCase() + t.slice(1);
const corta = (dia) => F_CORTA.format(mediodia(dia)).replace(".", "");
const hora = (iso) => F_HORA.format(new Date(iso));
const faltan = (dia) => Math.round((mediodia(dia) - mediodia(diaLocal())) / 864e5);
const masDias = (dia, n) => {
  const d = mediodia(dia);
  d.setDate(d.getDate() + n);
  return diaLocal(d);
};

function cuando(dia) {
  const d = faltan(dia);
  if (d < -1) return `Venció hace ${-d} días`;
  if (d === -1) return "Venció ayer";
  if (d === 0) return "Hoy";
  if (d === 1) return "Mañana";
  return d < 7 ? `En ${d} días` : corta(dia);
}
function nombreDia(dia) {
  const d = faltan(dia);
  const largo = F_LARGA.format(mediodia(dia)).replace(",", "");
  return d === 0 ? "Hoy" : d === 1 ? "Mañana" : mayuscula(largo);
}
function llego(iso) {
  const d = -faltan(iso.slice(0, 10));
  return d <= 0 ? hora(iso) : d === 1 ? "Ayer" : corta(iso.slice(0, 10));
}
function remitente(t) {
  const m = t.match(/^\s*"?(.*?)"?\s*<([^<>]+)>\s*$/);
  return m ? m[1] || m[2] : t.trim();
}

// --- Datos ------------------------------------------------------------------------------------

function guardado(clave, sino) {
  try {
    return JSON.parse(localStorage.getItem(clave)) || sino;
  } catch (_) {
    return sino;
  }
}
function guardar(clave, valor) {
  try {
    localStorage.setItem(clave, JSON.stringify(valor));
  } catch (_) {
    // Sin espacio: se sigue con lo que hay en memoria.
  }
}

/** Lo último que mandó la Raspberry, y cuándo. */
let copia = guardado("copia", null);
// La que guardó una versión anterior no trae todo: se pide completa.
if (copia && !copia.datos.avisos) copia = null;
/** Cambios en camino; si la red se corta justo al mandarlos, se quedan y se repiten. */
let cola = guardado("cola", []);
let sinVincular = false;
/** "", "pidiendo" o el motivo por el que no se pudo. */
let conexion = "";
let ocupado = false;
let etiqueta = "";

/** La copia con los cambios pendientes ya puestos: la pantalla responde sin esperar a la red. */
function vista() {
  const d = JSON.parse(JSON.stringify(copia.datos));
  for (const c of cola) {
    const p = d.pendientes.find((x) => x.id === c.pendiente);
    if (c.tipo === "pendiente_hecho" && p) p.hecho = c.hecho;
    else if (c.tipo === "pendiente_guardar") {
      const nuevo = { titulo: c.titulo, limite: c.limite, prioridad: c.prioridad, lista: c.lista };
      if (p) Object.assign(p, nuevo);
      else if (!c.pendiente) d.pendientes.push({ ...nuevo, id: c.id, detalle: "", enviando: true });
    } else if (c.tipo === "habito_hecho") {
      const x = d.habitos.find((y) => y.id === c.habito);
      if (x) x.hechos = x.hechos.filter((y) => y !== c.dia).concat(c.hecho ? c.dia : []);
    } else if (c.tipo === "correo_leido") d.correos.forEach((x) => x.id === c.correo && (x.urgente = false));
    else if (c.tipo === "deseo_cumplido") d.deseos.forEach((x) => x.id === c.deseo && (x.cumplido = c.cumplido));
    else if (c.tipo === "deseo_nuevo") d.deseos.unshift({ id: c.id, nombre: c.nombre, tipo: c.clase, nota: "", prioridad: 2, enviando: true });
    else if (c.tipo === "movimiento_nuevo") {
      const deuda = d.presupuesto.deudas.find((x) => x.id === c.deuda);
      const ahorro = d.presupuesto.apartados.find((x) => x.clase === "ahorro");
      if (deuda) deuda.saldo = Math.max(0, deuda.saldo - c.monto);
      if (ahorro && c.apartado === ahorro.id) d.presupuesto.ahorrado += c.monto;
      const deDeudas = d.presupuesto.apartados.find((x) => x.clase === "deudas");
      d.presupuesto.movimientos.unshift({ id: c.id, dia: c.dia, tipo: c.clase, monto: c.monto, concepto: c.concepto, apartado: deuda && deDeudas ? deDeudas.id : c.apartado, deuda: c.deuda, enviando: true });
    } else if (c.tipo === "fallas_vistas") d.fallas = d.fallas.filter((f) => f.sigue);
  }
  d.pendientes.sort((a, b) => (a.limite || "9").localeCompare(b.limite || "9") || b.prioridad - a.prioridad);
  return d;
}

function pedir(ruta, cuerpo) {
  const corte = new AbortController();
  const reloj = setTimeout(() => corte.abort(), 20000);
  const cabeceras = { "X-Pendientes": "1" };
  if (cuerpo) cabeceras["Content-Type"] = "application/json";
  else if (etiqueta) cabeceras["If-None-Match"] = etiqueta;
  return fetch(ruta, {
    method: cuerpo ? "POST" : "GET",
    headers: cabeceras,
    body: cuerpo && JSON.stringify(cuerpo),
    cache: "no-store",
    credentials: "same-origin",
    signal: corte.signal,
  }).finally(() => clearTimeout(reloj));
}

/** Manda lo que falte y trae lo nuevo. Una a la vez. */
async function sincronizar() {
  if (ocupado || sinVincular) return;
  ocupado = true;
  const antes = sinRed();
  let igual = false;
  conexion = "pidiendo";
  estado();
  const van = cola.slice(0, 50);
  try {
    const r = await pedir(van.length ? "cambios" : "datos", van.length ? van : null);
    if (r.status === 401) return desvinculado();
    igual = r.status === 304 && !antes;
    if (r.status === 400 && van.length) {
      // No lo entendió y no lo va a entender: guardarlo trabaría a los demás.
      quitar(van);
      avisar("Un cambio no se pudo guardar. Vuelve a hacerlo.");
    } else if (r.status !== 304) {
      if (!r.ok) throw new Error(r.status);
      const d = await r.json();
      etiqueta = van.length ? "" : r.headers.get("ETag") || "";
      quitar(van);
      if (d.rechazados && d.rechazados.length) avisar(d.rechazados[0]);
      delete d.rechazados;
      copia = { datos: d };
    }
    copia.cuando = Date.now();
    guardar("copia", copia);
    conexion = "";
    intentos = 0;
  } catch (_) {
    conexion = navigator.onLine ? "La Raspberry no contesta." : "Este teléfono no tiene internet.";
    reintentar();
  } finally {
    ocupado = false;
  }
  // Sin nada nuevo no se redibuja: lo que esté desplegado se queda así.
  if (igual) estado();
  else pintar();
  if (!conexion && cola.length) sincronizar();
  seguirResumen();
}

// --- Resumen ----------------------------------------------------------------------------------

/** Si está desplegado. Se queda así aunque la pantalla se vuelva a dibujar. */
let completo = false;
/** Desde una notificación: el resumen completo y al día. */
function abrirResumen() {
  completo = true;
  history.replaceState(null, "", "#hoy");
  ultima = "";
  pintar();
  scrollTo(0, 0);
  sincronizar();
}
let resumenDe = "";
let relojResumen = 0;
let pidiendoResumen = false;
/** Solo este botón usa Claude. La Raspberry revisa el correo, lo redacta y aquí se espera. */
async function pedirResumen() {
  if (pidiendoResumen || copia.datos.haciendo) return;
  pidiendoResumen = true;
  estado();
  try {
    const r = await pedir("resumen", {});
    if (r.status === 401) return desvinculado();
    if (!r.ok) throw new Error(r.status);
    resumenDe = (copia.datos.resumen && copia.datos.resumen.hecho) || "no había";
    copia.datos.haciendo = true;
  } catch (_) {
    avisar("Error de red. No se pidió el resumen.");
  } finally {
    pidiendoResumen = false;
  }
  estado();
  seguirResumen();
}
/** Mientras se hace, pregunta cada pocos segundos si ya está. */
function seguirResumen() {
  clearTimeout(relojResumen);
  if (sinVincular || !copia || sinRed()) return;
  if (copia.datos.haciendo) {
    relojResumen = setTimeout(() => document.hidden || sincronizar(), 4000);
  } else if (resumenDe) {
    const llego = copia.datos.resumen && copia.datos.resumen.hecho !== resumenDe;
    resumenDe = "";
    avisar(llego ? "Resumen actualizado" : "La Raspberry no terminó el resumen. Vuelve a intentarlo.");
  }
}

/** Espera a que vuelva la conexión, cada vez con más calma y solo con la app a la vista. */
let intentos = 0;
let relojRed = 0;
function reintentar() {
  clearTimeout(relojRed);
  relojRed = setTimeout(() => document.hidden || sincronizar(), Math.min(15 * 2 ** intentos++, 300) * 1000);
}
const sinRed = () => conexion !== "" && conexion !== "pidiendo";
function quitar(van) {
  const ids = new Set(van.map((c) => c.id));
  cola = cola.filter((c) => !ids.has(c.id));
  guardar("cola", cola);
}

/** Si se desvinculó desde la laptop, aquí no debe quedar nada. */
function desvinculado() {
  localStorage.clear();
  copia = null;
  cola = [];
  etiqueta = "";
  sinVincular = true;
  ocupado = false;
  pintar();
}

const nuevoId = () => Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(16).padStart(2, "0")).join("");
let espera = 0;
/** Guarda un cambio. Con error de red no se acepta: hay que esperar a la Raspberry. */
function cambiar(c) {
  if (sinRed()) {
    pintar();
    avisar("Error de red. No se guardó el cambio.");
    return false;
  }
  cola.push({ id: nuevoId(), ...c });
  guardar("cola", cola);
  pintar();
  clearTimeout(espera);
  // Una pausa corta junta varios toques en un solo envío.
  espera = setTimeout(sincronizar, 800);
  return true;
}

let relojAviso = 0;
function avisar(texto, deshacer) {
  const caja = document.getElementById("aviso");
  const cerrar = () => caja.replaceChildren();
  clearTimeout(relojAviso);
  caja.replaceChildren(
    h("div", null, h("span", null, texto), deshacer && h("button", { onclick: () => (cerrar(), deshacer()) }, "Deshacer")),
  );
  relojAviso = setTimeout(cerrar, 5000);
}

// --- Partes que se repiten --------------------------------------------------------------------

const seccion = (titulo, cuenta, ...dentro) =>
  h("section", null, h("h2", null, titulo, cuenta ? h("span", null, ` ${cuenta}`) : null), ...dentro);
const vacio = (titulo, texto) => h("div.vacio", null, h("b", null, titulo), texto);

function marca(hecho, texto, alCambiar) {
  return h(
    "button.marca",
    {
      role: "checkbox",
      "aria-checked": String(!!hecho),
      "aria-label": texto,
      onclick: (e) => {
        // Se dibuja ya; la lista se acomoda cuando se alcanza a ver la palomita.
        e.currentTarget.setAttribute("aria-checked", String(!hecho));
        setTimeout(alCambiar, 260);
      },
    },
    h("i", null, icono("check", 18)),
  );
}

function filaPendiente(p) {
  const dato = [p.lista];
  if (p.prioridad === 3) dato.unshift("Alta");
  const tarde = p.limite && faltan(p.limite) < 0;
  const abajo = h("span.dato", null, p.limite && h(tarde ? "b.tarde" : "b", null, cuando(p.limite)), p.limite ? " · " : "", dato.join(" · "));
  const cuerpo = [h("span.titulo", null, p.titulo), abajo];
  if (p.enviando) {
    abajo.append(" · Guardando…");
    return h("li.fila", null, h("span.marca", null, h("i")), h("div.abre", null, ...cuerpo));
  }
  return h(
    "li.fila",
    null,
    marca(false, `Marcar «${p.titulo}» como hecho`, () => {
      if (cambiar({ tipo: "pendiente_hecho", pendiente: p.id, hecho: true })) avisar("Hecho", () => cambiar({ tipo: "pendiente_hecho", pendiente: p.id, hecho: false }));
    }),
    h("button.abre", { onclick: () => ir(`pendiente-${p.id}`) }, ...cuerpo),
  );
}
const lista = (filas) => h("ul.lista", null, ...filas);

/** Lo que tiene fecha, por día: eventos, pagos, correos con fecha límite y pendientes. */
function citas(d) {
  const r = [];
  for (const e of d.eventos) {
    let dia = e.inicio.slice(0, 10);
    const ultimo = e.fin.endsWith("T00:00:00") && e.fin > e.inicio ? masDias(e.fin.slice(0, 10), -1) : e.fin.slice(0, 10);
    // Uno de varios días sale en cada uno.
    for (let i = 0; dia <= ultimo && i < 60; i++, dia = masDias(dia, 1)) {
      const empieza = dia === e.inicio.slice(0, 10);
      r.push({ dia, hora: e.todo_el_dia || !empieza ? "" : e.inicio, fin: e.todo_el_dia ? "" : e.fin, titulo: e.titulo, dato: e.lugar });
    }
  }
  for (const p of d.pagos) r.push({ dia: p.dia, hora: "", titulo: p.cancelar ? `Cancelar ${p.nombre}` : p.nombre, dato: p.cancelar ? "Antes del cobro de este día" : `Pago · ${dinero(p.monto)}` });
  for (const c of d.correos) {
    if (!c.limite || c.conPendiente) continue;
    r.push({ dia: c.limite, hora: "", titulo: c.categoria === "pago" ? remitente(c.remitente) : c.asunto, dato: c.categoria === "pago" ? "Pago que llegó por correo" : "Llegó por correo" });
  }
  for (const p of d.pendientes) if (!p.hecho && p.limite) r.push({ dia: p.limite, hora: "", titulo: p.titulo, dato: "Pendiente", pendiente: p.enviando ? 0 : p.id });
  return r.sort((a, b) => a.dia.localeCompare(b.dia) || a.hora.localeCompare(b.hora));
}
const filaCita = (c) => {
  const dentro = [h("span.titulo", null, c.titulo), c.dato && h("span.dato", null, c.dato)];
  return h(
    "li.fila",
    null,
    h("span.hora", null, c.hora ? hora(c.hora) : "Todo el día"),
    c.pendiente ? h("button.abre", { onclick: () => ir(`pendiente-${c.pendiente}`) }, ...dentro) : h("div.abre", null, ...dentro),
  );
};

/** Abre la app de Gmail. Ella no deja que otra le abra un correo exacto (esa entrada pide un permiso que solo
    tienen las apps de Google), así que el correo sigue aquí hasta que se lea. Fuera de Android, abre su página. */
function enGmail(d, ids) {
  const id = (ids || []).find((x) => d.gmail[x]);
  if (!id) return null;
  if (/Android/.test(navigator.userAgent)) {
    // Si no se puede, regresa aquí y lo dice; nunca manda al navegador.
    const aqui = encodeURIComponent(location.href.split("#")[0] + "#sin-gmail");
    return h("a.boton.gmail", { href: `intent:#Intent;action=android.intent.action.MAIN;package=com.google.android.gm;S.browser_fallback_url=${aqui};end` }, icono("mail", 20), "Abrir Gmail");
  }
  const [correo, cuenta] = d.gmail[id];
  const pagina = `https://accounts.google.com/AccountChooser?Email=${encodeURIComponent(cuenta || "")}&continue=${encodeURIComponent(`https://mail.google.com/mail/#all/${correo}`)}`;
  // Después de abrirlo: si se redibuja antes, el enlace se pierde.
  return h("a.boton.gmail", { href: pagina, target: "_blank", rel: "noreferrer", onclick: () => setTimeout(() => sinRed() || cambiar({ tipo: "correo_leido", correo: id }), 0) }, icono("mail", 20), "Abrir en Gmail");
}
function sinGmail() {
  if (location.hash !== "#sin-gmail") return;
  history.replaceState(null, "", "#hoy");
  avisar("No se pudo abrir la app de Gmail.");
}

// --- Pantallas --------------------------------------------------------------------------------

const tocaHoy = (x) => x.dias.includes(new Date().getDay());
const hechoHoy = (x) => x.hechos.includes(diaLocal());
const DIAS = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
function filaHabito(x) {
  const dias = x.dias.length === 7 ? "Todos los días" : mayuscula(x.dias.map((n) => DIAS[n]).join(", "));
  const semana = x.hechos.length ? ` · ${x.hechos.length} en los últimos 7 días` : "";
  return h(
    "li.fila",
    null,
    tocaHoy(x)
      ? marca(hechoHoy(x), `${x.nombre}, hoy`, () => cambiar({ tipo: "habito_hecho", habito: x.id, dia: diaLocal(), hecho: !hechoHoy(x) }))
      : h("span.sangria"),
    h("div.abre", null, h("span.titulo", null, x.nombre), h("span.dato", null, x.hora ? `${hora(`2000-01-01T${x.hora}`)} · ` : "", dias, semana)),
  );
}

/** El dashboard se abre aquí mismo y «Atrás» regresa; con error de red no hay qué abrir. */
function sinDashboard(e) {
  if (!sinRed()) return;
  e.preventDefault();
  avisar("Error de red. El dashboard abre cuando vuelva la conexión.");
}

function hoy(d) {
  const partes = [];
  if (d.fallas.length) {
    partes.push(
      ...d.fallas.map((f) => h("div.importante.falla", null, h("strong", null, f.titulo), f.detalle || (f.sigue ? "Sigue fallando." : "Ya se arregló."))),
      d.fallas.some((f) => !f.sigue) && h("button.boton.ancho", { onclick: () => cambiar({ tipo: "fallas_vistas" }) }, "Entendido"),
    );
  }
  const r = d.resumen;
  const nombrados = new Set(r ? r.explicacion.filter((x) => x.importante).flatMap((x) => x.correos) : []);
  if (r) partes.push(...r.explicacion.filter((x) => x.importante).map((x) => h("div.importante", null, h("strong", null, "Importante"), x.texto, enGmail(d, x.correos))));
  // Llegaron después del resumen, o no los nombró.
  for (const c of d.correos.filter((x) => x.urgente && !nombrados.has(x.id)).slice(0, 3)) {
    partes.push(h("div.importante", null, h("strong", null, `Correo de ${remitente(c.remitente)}`), c.asunto, enGmail(d, [c.id])));
  }
  if (r) {
    const resto = r.explicacion.filter((x) => !x.importante);
    // Pendientes y citas ya salen abajo, completos.
    const puntos = r.puntos.filter((p) => p.tipo !== "pendiente" && p.tipo !== "cita");
    partes.push(
      h("p.frase", null, r.frase),
      (resto.length || puntos.length) &&
        h("details", { open: completo, ontoggle: (e) => (completo = e.target.open) }, h("summary", null, "Leer el resumen completo"), ...[...resto, ...puntos].map((x) => h("div.parte", null, h("p", null, x.texto), enGmail(d, x.correos)))),
      r.nota && h("p.dato", null, `Este resumen se hizo sin Claude. ${r.nota}`),
    );
  } else partes.push(h("p.frase", null, "Aún no hay resumen de hoy."), h("p.dato", null, "La Raspberry lo hace sola a sus horas. Si lo quieres ahora, pulsa «Actualizar»."));

  const urgentes = d.pendientes.filter((p) => !p.hecho && p.limite && faltan(p.limite) <= 0);
  const ya = new Date();
  const deHoy = citas(d).filter((c) => c.dia === diaLocal() && c.pendiente === undefined && !(c.fin && new Date(c.fin) < ya));
  const habitos = d.habitos.filter(tocaHoy);
  return [
    h("section", null, ...partes),
    invitarAvisos(d),
    seccion("Por hacer", urgentes.length, urgentes.length ? lista(urgentes.map(filaPendiente)) : vacio("Nada vence hoy", "Lo que tenga fecha de hoy, o ya haya vencido, aparecerá aquí.")),
    deHoy.length > 0 && seccion("En tu calendario", 0, lista(deHoy.map(filaCita))),
    habitos.length > 0 && seccion("Rutina", `${habitos.filter(hechoHoy).length} de ${habitos.length}`, lista(habitos.map(filaHabito))),
    dashboard(),
  ];
}

function pendientes(d) {
  const abiertos = d.pendientes.filter((p) => !p.hecho);
  if (!abiertos.length) return [vacio("No tienes pendientes", "Agrega uno con «Nuevo».")];
  const grupos = [
    ["Vencidos", (p) => p.limite && faltan(p.limite) < 0],
    ["Hoy", (p) => p.limite && faltan(p.limite) === 0],
    ["Próximos", (p) => p.limite && faltan(p.limite) > 0],
    ["Sin fecha", (p) => !p.limite],
  ];
  return grupos.map(([titulo, es]) => {
    const suyos = abiertos.filter(es);
    return suyos.length > 0 && seccion(titulo, suyos.length, lista(suyos.map(filaPendiente)));
  });
}

let mes = diaLocal().slice(0, 7);
let elegido = diaLocal();
const F_MES = formato({ month: "long", year: "numeric" });
const mesMas = (m, n) => diaLocal(new Date(Number(m.slice(0, 4)), Number(m.slice(5, 7)) - 1 + n, 1)).slice(0, 7);
function calendario(d) {
  const todas = citas(d);
  const porDia = new Map();
  for (const c of todas) porDia.set(c.dia, (porDia.get(c.dia) || 0) + 1);
  const hoyEs = diaLocal();
  const mover = (n) => () => {
    mes = mesMas(mes, n);
    elegido = mes === hoyEs.slice(0, 7) ? hoyEs : `${mes}-01`;
    pintar();
  };
  const primero = mediodia(`${mes}-01`);
  // La semana empieza en lunes.
  const antes = (primero.getDay() + 6) % 7;
  const total = new Date(primero.getFullYear(), primero.getMonth() + 1, 0).getDate();
  const casillas = Array.from({ length: total }, (_, i) => {
    const dia = `${mes}-${dos(i + 1)}`;
    const n = porDia.get(dia) || 0;
    return h(
      dia === hoyEs ? "button.dia.hoy" : "button.dia",
      { "aria-pressed": String(dia === elegido), "aria-label": `${F_LARGA.format(mediodia(dia))}${n ? `, ${n} en tu calendario` : ""}`, onclick: () => ((elegido = dia), pintar()) },
      i + 1,
      n > 0 && h("i"),
    );
  });
  const delDia = todas.filter((c) => c.dia === elegido);
  const luego = todas.filter((c) => c.dia > elegido && c.dia >= hoyEs).slice(0, 6);
  // Lo que manda la Raspberry: el mes pasado y cinco adelante.
  const tope = (n) => mesMas(hoyEs.slice(0, 7), n) === mes;
  return [
    h(
      "section",
      null,
      h(
        "div.mes",
        null,
        h("h2", { "aria-live": "polite" }, mayuscula(F_MES.format(primero))),
        elegido !== hoyEs && h("button.hoyes", { onclick: () => ((elegido = hoyEs), (mes = hoyEs.slice(0, 7)), pintar()) }, "Hoy"),
        h("button.flecha", { "aria-label": "Mes anterior", disabled: tope(-1), onclick: mover(-1) }, icono("izquierda")),
        h("button.flecha", { "aria-label": "Mes siguiente", disabled: tope(5), onclick: mover(1) }, icono("derecha")),
      ),
      h("div.semana", { "aria-hidden": "true" }, ...["L", "M", "M", "J", "V", "S", "D"].map((x) => h("span", null, x))),
      h("div.dias", null, ...Array.from({ length: antes }, () => h("span")), ...casillas),
    ),
    seccion(nombreDia(elegido), 0, delDia.length ? lista(delDia.map(filaCita)) : vacio("Día libre", "No tienes eventos, pagos ni pendientes con esta fecha.")),
    ...[...new Set(luego.map((c) => c.dia))].map((dia) => seccion(nombreDia(dia), 0, lista(luego.filter((c) => c.dia === dia).map(filaCita)))),
  ];
}

function mas(d) {
  const fila = (ruta, nombre, dato) =>
    h("li.fila", null, h("span.sangria", null, icono(ruta)), h("button.abre", { onclick: () => ir(ruta) }, h("span.titulo", null, nombre), h("span.dato", null, dato)));
  const deHoy = d.habitos.filter(tocaHoy);
  const deseos = d.deseos.filter((x) => !x.cumplido).length;
  const activas = d.postulaciones.length;
  return [
    h(
      "section",
      null,
      lista([
        fila("presupuesto", "Presupuesto", "Tu dinero del mes, cobros y deudas"),
        fila("rutina", "Rutina", deHoy.length ? `${deHoy.filter(hechoHoy).length} de ${deHoy.length} hábitos de hoy` : "Hoy no toca ningún hábito"),
        fila("deseos", "Deseos", deseos ? `${deseos} en tu lista` : "Tu lista está vacía"),
        fila("postulaciones", "Postulaciones", `${activas} ${activas === 1 ? "activa" : "activas"}${d.conTrabajo ? ", solo las que pagan más" : ""}`),
      ]),
    ),
    h("section", null, lista([fila("notificaciones", "Notificaciones", estadoAvisos(d))])),
    dashboard(),
    h("p.dato", null, "Los ajustes están en la app de tu laptop."),
  ];
}
const dashboard = () => h("a.toca.enlace", { href: "raspberry/", onclick: sinDashboard }, icono("raspberry", 22), h("span", null, "Dashboard de la Raspberry"), icono("derecha", 20));

function rutina(d) {
  if (!d.habitos.length) return [vacio("Aún no tienes hábitos", "Agrega el primero en la app de tu laptop, en Rutina.")];
  const hoyToca = d.habitos.filter(tocaHoy);
  const otros = d.habitos.filter((x) => !tocaHoy(x));
  return [
    hoyToca.length > 0 && seccion("Hoy", `${hoyToca.filter(hechoHoy).length} de ${hoyToca.length}`, lista(hoyToca.map(filaHabito))),
    otros.length > 0 && seccion("Otros días", 0, lista(otros.map(filaHabito))),
  ];
}

const CLASES = [["comprar", "Comprar"], ["viaje", "Viaje"], ["aprender", "Aprender"], ["meta", "Meta"]];
function deseos(d) {
  const fila = (x) =>
    h(
      "li.fila",
      null,
      x.enviando ? h("span.marca", null, h("i")) : marca(!!x.cumplido, `«${x.nombre}» cumplido`, () => cambiar({ tipo: "deseo_cumplido", deseo: x.id, cumplido: !x.cumplido })),
      h("div.abre", null, h("span.titulo", null, x.nombre), h("span.dato", null, (CLASES.find(([c]) => c === x.tipo) || ["", x.tipo])[1], x.prioridad === 3 && " · Prioridad alta", x.nota && ` · ${x.nota}`, x.enviando && " · Guardando…")),
    );
  const faltantes = d.deseos.filter((x) => !x.cumplido);
  const cumplidos = d.deseos.filter((x) => x.cumplido);
  return [
    faltantes.length ? h("section", null, lista(faltantes.map(fila))) : vacio("Tu lista está vacía", "Agrega algo que quieras comprar, aprender o visitar."),
    cumplidos.length > 0 && seccion("Cumplidos", cumplidos.length, lista(cumplidos.map(fila))),
  ];
}

function postulaciones(d) {
  if (!d.postulaciones.length) return [vacio("Sin postulaciones activas", d.conTrabajo ? "Solo se muestran las que pagan más que tu trabajo." : "Las de tu Excel que sigan activas aparecerán aquí.")];
  return [h("section", null, lista(d.postulaciones.map((v) => h("li.fila", null, h("div.abre.sola", null, h("span.titulo", null, v.puesto), h("span.dato", null, h("b", null, v.estado), ` · ${[v.empresa, v.plataforma].filter(Boolean).join(" · ")}`))))))];
}

function formulario(d, id) {
  const p = id ? d.pendientes.find((x) => x.id === id) : { titulo: "", limite: "", prioridad: 2, lista: "Personal" };
  if (!p) return [volver(), vacio("Ese pendiente ya no está", "Quizá lo terminaste en la laptop.")];
  const opciones = (nombre, valores, actual) =>
    h("div.opciones", null, ...valores.map(([v, t]) => h("label", null, h("input", { type: "radio", name: nombre, value: v, checked: String(actual) === String(v) }), h("span", null, t))));
  const error = h("p.error", { role: "alert", hidden: true });
  const enviar = (e) => {
    e.preventDefault();
    const f = new FormData(e.target);
    const titulo = f.get("titulo").trim();
    error.textContent = "Escribe qué tienes pendiente.";
    error.hidden = !!titulo;
    if (!titulo) return e.target.titulo.focus();
    if (sinRed()) {
      // Lo escrito se queda aquí para guardarlo cuando vuelva.
      error.textContent = "Error de red. Espera a que vuelva la conexión y pulsa otra vez.";
      error.hidden = false;
      return;
    }
    const c = { tipo: "pendiente_guardar", titulo, limite: f.get("limite") || null, prioridad: Number(f.get("prioridad")), lista: f.get("lista") };
    if (id) c.pendiente = id;
    atras();
    cambiar(c);
    avisar(id ? "Cambios guardados" : "Pendiente agregado");
  };
  return [
    volver(),
    h("h1.cabeza", null, id ? "Editar pendiente" : "Nuevo pendiente"),
    h(
      "form",
      { onsubmit: enviar, novalidate: true },
      h("label", null, h("span", null, "Qué tienes pendiente"), h("input.campo", { name: "titulo", value: p.titulo, maxlength: 300, autocomplete: "off", enterkeyhint: "done" }), error),
      p.detalle && h("p.dato", null, p.detalle),
      h("label", null, h("span", null, "Fecha límite (opcional)"), h("input.campo", { name: "limite", type: "date", value: p.limite })),
      h("fieldset", null, h("legend", null, "Prioridad"), opciones("prioridad", [[3, "Alta"], [2, "Media"], [1, "Baja"]], p.prioridad)),
      h("fieldset", null, h("legend", null, "Lista"), opciones("lista", [["Personal", "Personal"], ["Casa", "Casa"], ["Trabajo", "Trabajo"]], p.lista)),
      h("button.boton.principal.ancho", null, id ? "Guardar cambios" : "Agregar pendiente"),
    ),
  ];
}
const volver = () => h("a.volver", { href: "#hoy", onclick: (e) => (e.preventDefault(), atras()) }, icono("izquierda", 20), "Volver");

function nuevoDeseo() {
  const error = h("p.error", { role: "alert", hidden: true });
  const enviar = (e) => {
    e.preventDefault();
    const f = new FormData(e.target);
    const nombre = f.get("titulo").trim();
    error.textContent = nombre ? "Error de red. Espera a que vuelva la conexión y pulsa otra vez." : "Escribe qué deseas.";
    error.hidden = !!nombre && !sinRed();
    if (!error.hidden) return;
    atras();
    cambiar({ tipo: "deseo_nuevo", nombre, clase: f.get("clase") });
    avisar("Deseo agregado");
  };
  return [
    volver(),
    h("h1.cabeza", null, "Nuevo deseo"),
    h(
      "form",
      { onsubmit: enviar, novalidate: true },
      h("label", null, h("span", null, "Qué deseas"), h("input.campo", { name: "titulo", maxlength: 300, autocomplete: "off", enterkeyhint: "done" }), error),
      h("fieldset", null, h("legend", null, "Tipo"), h("div.opciones.dos", null, ...CLASES.map(([v, t], i) => h("label", null, h("input", { type: "radio", name: "clase", value: v, checked: i === 0 }), h("span", null, t))))),
      h("button.boton.principal.ancho", null, "Agregar deseo"),
    ),
  ];
}

/** Manda el código. Devuelve "" si quedó vinculado o el motivo por el que no. */
async function mandarCodigo(codigo) {
  try {
    // En orden: el de Android también dice «Linux».
    const nombre = ["Android", "Windows", "iPhone", "iPad", "Mac", "Linux"].find((x) => navigator.userAgent.includes(x)) || "";
    const r = await pedir("vincular", { codigo, nombre });
    if (r.ok) return "";
    return r.status === 403 ? "Ese código no es o ya venció. Pide otro en tu laptop." : "La Raspberry no pudo contestar. Vuelve a intentarlo.";
  } catch (_) {
    return "No hay conexión con la Raspberry. Revisa tu internet y vuelve a intentarlo.";
  }
}

function vincular(motivo) {
  const error = h("p.error", { role: "alert", hidden: !motivo }, motivo);
  const boton = h("button.boton.principal.ancho", null, "Vincular dispositivo");
  const falla = (t) => {
    error.textContent = t;
    error.hidden = false;
  };
  const enviar = async (e) => {
    e.preventDefault();
    const codigo = e.target.codigo.value.replace(/\D/g, "");
    if (codigo.length !== 8) return falla("El código tiene 8 números.");
    boton.disabled = true;
    boton.textContent = "Vinculando…";
    error.hidden = true;
    const no = await mandarCodigo(codigo);
    if (!no) {
      sinVincular = false;
      history.replaceState(null, "", "#hoy");
      pintar();
      return sincronizar();
    }
    falla(no);
    boton.disabled = false;
    boton.textContent = "Vincular dispositivo";
  };
  return h(
    "div.vincular",
    null,
    h("h1", null, "Vincula este dispositivo"),
    h("p", null, "En tu laptop abre Pendientes, entra a Ajustes y pulsa «Vincular dispositivo». Escribe aquí el código que aparece."),
    h(
      "form",
      { onsubmit: enviar, novalidate: true },
      h("label", null, h("span", null, "Código de 8 números"), h("input.campo.codigo", { name: "codigo", inputmode: "numeric", autocomplete: "one-time-code", maxlength: 9 })),
      error,
      boton,
    ),
  );
}

// --- Navegación -------------------------------------------------------------------------------

const PANTALLAS = { hoy: ["Hoy", hoy], calendario: ["Calendario", calendario], pendientes: ["Pendientes", pendientes], mas: ["Más", mas] };
/** Se abren desde «Más». */
const DENTRO = { notificaciones: ["Notificaciones", notificaciones], presupuesto: ["Presupuesto", presupuesto], rutina: ["Rutina", rutina], deseos: ["Deseos", deseos], postulaciones: ["Postulaciones", postulaciones] };
const actual = () => location.hash.slice(1) || "hoy";
const esFormulario = (r) => r === "nuevo" || r === "deseo" || r === "movimiento" || /^(pendiente|abono)-/.test(r);
/** Cuántas pantallas se abrieron encima: cada entrada del historial guarda su lugar. */
const dentro = () => (history.state && history.state.dentro) || 0;
function ir(ruta) {
  history.pushState({ dentro: dentro() + 1 }, "", `#${ruta}`);
  pintar();
}
function cambiarPor(ruta) {
  history.replaceState(history.state, "", `#${ruta}`);
  pintar();
}
/** Vuelve a donde estaba; si se abrió directo aquí, a la lista. */
function atras() {
  if (dentro()) history.back();
  else if (actual() === "movimiento" || actual().startsWith("abono-")) cambiarPor("presupuesto");
  else cambiarPor(DENTRO[actual()] || actual() === "deseo" ? "mas" : "pendientes");
}

function estado() {
  const e = document.getElementById("estado");
  if (!e || !copia) return;
  const cuando = new Date(copia.cuando || 0);
  const dia = diaLocal(cuando) === diaLocal() ? "" : ` del ${corta(diaLocal(cuando))}`;
  const datosDe = `las ${F_HORA.format(cuando)}${dia}`;
  const boton = (t) => h("button", { onclick: sincronizar }, t);
  e.className = sinRed() ? "importante falla red" : "estado";
  if (sinRed()) {
    e.replaceChildren(h("strong", null, "Error de red"), h("span", null, `${conexion} Para hacer cambios, espera a que vuelva la conexión. Mientras, ves lo que llegó a ${datosDe}`), boton("Reintentar"));
  } else if (actual() === "hoy" || !(PANTALLAS[actual()] || DENTRO[actual()])) {
    // «Actualizar» es solo del resumen, como en la laptop; lo demás llega solo.
    const { resumen: r, haciendo } = copia.datos;
    const espera = haciendo || pidiendoResumen;
    e.replaceChildren(
      h("span", { role: "status" }, espera ? "La Raspberry está haciendo tu resumen…" : r ? `Resumen de las ${hora(r.hecho)}` : "Sin resumen todavía"),
      espera ? "" : h("button", { onclick: pedirResumen }, "Actualizar"),
    );
  } else e.replaceChildren(h("span", null, conexion ? "Buscando lo nuevo…" : `Al día a ${datosDe}`));
}

let ultima = "";
function pintar() {
  const main = document.getElementById("pantalla");
  const barra = document.getElementById("barra");
  const ruta = actual();
  const mismo = ruta === ultima;
  // Mientras se escribe, lo que llegue de la red no borra el formulario.
  if (mismo && esFormulario(ruta) && copia && main.querySelector("form")) return;
  ultima = ruta;
  const y = mismo ? scrollY : 0;
  barra.hidden = sinVincular || !copia || esFormulario(ruta);
  if (sinVincular) return main.replaceChildren(vincular());
  if (!copia) {
    if (sinRed()) {
      return main.replaceChildren(h("div.vincular", null, h("h1", null, "Error de red"), h("p", null, `${conexion} Los datos aparecerán solos cuando vuelva la conexión.`), h("button.boton.principal.ancho", { onclick: sincronizar }, "Reintentar")));
    }
    return main.replaceChildren(h("div.espera", { "aria-label": "Cargando" }, h("i"), h("i"), h("i"), h("i")));
  }
  const d = vista();
  if (esFormulario(ruta)) {
    const [cual, id] = ruta.split("-");
    const hecho = cual === "deseo" ? nuevoDeseo() : cual === "movimiento" || cual === "abono" ? nuevoMovimiento(d, Number(id)) : formulario(d, Number(id) || 0);
    main.replaceChildren(...hecho.filter(Boolean));
    scrollTo(0, 0);
    const primero = main.querySelector(ruta === "movimiento" ? "[name=monto]" : ruta === "nuevo" || ruta === "deseo" ? "[name=titulo]" : "none");
    if (primero) primero.focus();
    return;
  }
  const [titulo, hacer] = PANTALLAS[ruta] || DENTRO[ruta] || PANTALLAS.hoy;
  const nuevo = hacer === deseos ? "deseo" : hacer === presupuesto ? "movimiento" : [hoy, pendientes, calendario].includes(hacer) ? "nuevo" : "";
  main.replaceChildren(
    ...(DENTRO[ruta] ? [volver()] : []),
    h("header.cabeza", null, h("h1", null, titulo === "Hoy" ? mayuscula(F_LARGA.format(new Date()).replace(",", "")) : titulo), h("div.estado", { id: "estado" })),
    ...hacer(d).filter(Boolean),
    ...(nuevo ? [h("button.boton.principal.nuevo", { onclick: () => ir(nuevo), "aria-label": { deseo: "Nuevo deseo", movimiento: "Nuevo movimiento", nuevo: "Nuevo pendiente" }[nuevo] }, icono("mas", 22), "Nuevo")] : []),
  );
  estado();
  const vencen = d.pendientes.filter((p) => !p.hecho && p.limite && faltan(p.limite) <= 0).length;
  barra.replaceChildren(
    ...Object.entries(PANTALLAS).map(([id, [nombre, f]]) => {
      const n = id === "pendientes" ? vencen : 0;
      return h(
        "a",
        {
          href: `#${id}`,
          "aria-current": f === hacer || (id === "mas" && DENTRO[ruta]) ? "page" : null,
          onclick: (e) => {
            // Atrás siempre regresa a Hoy y de ahí sale, como en cualquier app de Android.
            e.preventDefault();
            if (id === actual()) return scrollTo(0, 0);
            if (actual() === "hoy") ir(id);
            else if (id === "hoy" && dentro()) history.back();
            else cambiarPor(id);
          },
        },
        h("span", null, icono(id === "mas" ? "puntos" : id)),
        nombre,
        n > 0 && h("b", { "aria-label": `${n} por atender` }, n),
      );
    }),
  );
  scrollTo(0, y);
}

addEventListener("popstate", () => (sinGmail(), pintar()));
addEventListener("online", sincronizar);
let visto = Date.now();
document.addEventListener("visibilitychange", () => {
  // Al volver a la app, si pasó más de un minuto. Con la pantalla apagada no se pide nada.
  if (document.hidden) visto = Date.now();
  else if (Date.now() - visto > 60000 || cola.length || sinRed()) {
    sincronizar();
    if (navigator.serviceWorker) navigator.serviceWorker.getRegistration().then((r) => r && r.update()).catch(() => {});
  } else seguirResumen();
});

/** La app de la laptop abre el dashboard con un código recién pedido: así no hay que escribirlo.
    Va después del #, que nunca viaja por la red, y se borra de la dirección antes de usarlo. */
async function vincularSolo(codigo) {
  history.replaceState(null, "", "#hoy");
  const no = await mandarCodigo(codigo);
  if (!no) return location.replace("raspberry/");
  if (!copia) {
    sinVincular = true;
    document.getElementById("pantalla").replaceChildren(vincular(no));
  } else {
    pintar();
    sincronizar();
  }
}

const codigoDeLaptop = /^#vincular=(\d{8})$/.exec(location.hash);
if (codigoDeLaptop) vincularSolo(codigoDeLaptop[1]);
else if (location.hash === "#resumen") abrirResumen();
else {
  sinGmail();
  pintar();
  sincronizar();
}
if ("serviceWorker" in navigator) {
  // Una versión nueva se instala sola: se descarga al abrir y la pantalla se recarga una vez.
  const conVersion = !!navigator.serviceWorker.controller;
  navigator.serviceWorker.addEventListener("controllerchange", () => conVersion && !esFormulario(actual()) && location.reload());
  navigator.serviceWorker.addEventListener("message", (e) => e.data === "resumen" && abrirResumen());
  navigator.serviceWorker.register("sw.js").catch(() => {});
  revisarAvisos();
}
