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
  agenda: "M5 6h14v13H5zM5 10h14M9 4v4M15 4v4",
  correo: "M4 6.5h16v11H4zM4.5 7l7.5 6 7.5-6",
  mas: "M12 5v14M5 12h14",
  check: "M5 12.5l5 5 9-10",
  derecha: "M9.5 6l6 6-6 6",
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
    const m = d.correos.find((x) => x.id === c.correo);
    if (c.tipo === "pendiente_hecho" && p) p.hecho = c.hecho;
    else if (c.tipo === "pendiente_guardar") {
      const nuevo = { titulo: c.titulo, limite: c.limite, prioridad: c.prioridad, lista: c.lista };
      if (p) Object.assign(p, nuevo);
      else if (!c.pendiente) d.pendientes.push({ ...nuevo, id: c.id, detalle: "", enviando: true });
    } else if (c.tipo === "habito_hecho" && c.dia === d.hoy) {
      const x = d.habitos.find((y) => y.id === c.habito);
      if (x) x.hecho = c.hecho;
    } else if (c.tipo === "correo_atendido" && m) m.fuera = c.atendido;
    else if (c.tipo === "correo_pendiente" && m) m.fuera = true;
    else if (c.tipo === "fallas_vistas") d.fallas = d.fallas.filter((f) => f.sigue);
  }
  d.correos = d.correos.filter((x) => !x.fuera);
  // Los hábitos marcados son del día en que se pidieron.
  if (d.hoy !== diaLocal()) d.habitos = [];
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
  conexion = "pidiendo";
  estado();
  const van = cola.slice(0, 50);
  try {
    const r = await pedir(van.length ? "cambios" : "datos", van.length ? van : null);
    if (r.status === 401) return desvinculado();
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
  pintar();
  if (!conexion && cola.length) sincronizar();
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

/** Lo que tiene fecha, por día: eventos, pagos y correos con fecha límite. */
function citas(d) {
  const r = [];
  const fin = masDias(diaLocal(), 14);
  for (const e of d.eventos) {
    let dia = e.inicio.slice(0, 10);
    const ultimo = e.fin.endsWith("T00:00:00") && e.fin > e.inicio ? masDias(e.fin.slice(0, 10), -1) : e.fin.slice(0, 10);
    // Uno de varios días sale en cada uno; los que ya pasaron, no.
    for (let i = 0; dia <= ultimo && dia <= fin && i < 60; i++, dia = masDias(dia, 1)) {
      const empieza = dia === e.inicio.slice(0, 10);
      if (dia >= diaLocal()) r.push({ dia, hora: e.todo_el_dia || !empieza ? "" : e.inicio, titulo: e.titulo, dato: e.lugar });
    }
  }
  for (const p of d.pagos) r.push({ dia: p.dia, hora: "", titulo: p.cancelar ? `Cancelar ${p.nombre}` : p.nombre, dato: p.cancelar ? "Antes del cobro de este día" : "Pago" });
  for (const c of d.correos) {
    if (!c.limite || c.conPendiente || c.limite < diaLocal() || c.limite > fin) continue;
    r.push({ dia: c.limite, hora: "", titulo: c.categoria === "pago" ? remitente(c.remitente) : c.asunto, dato: c.categoria === "pago" ? "Pago que llegó por correo" : "Llegó por correo" });
  }
  return r.sort((a, b) => a.dia.localeCompare(b.dia) || a.hora.localeCompare(b.hora));
}
const filaCita = (c) =>
  h("li.fila", null, h("span.hora", null, c.hora ? hora(c.hora) : "Todo el día"), h("div.abre", null, h("span.titulo", null, c.titulo), c.dato && h("span.dato", null, c.dato)));

// --- Pantallas --------------------------------------------------------------------------------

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
  if (r) {
    const resto = r.explicacion.filter((x) => !x.importante);
    // Pendientes y citas ya salen abajo, completos.
    const puntos = r.puntos.filter((p) => p.tipo !== "pendiente" && p.tipo !== "cita");
    partes.push(
      ...r.explicacion.filter((x) => x.importante).map((x) => h("p.importante", null, h("strong", null, "Importante"), x.texto)),
      h("p.frase", null, r.frase),
      (resto.length || puntos.length) &&
        h("details", null, h("summary", null, "Leer el resumen completo"), ...resto.map((x) => h("p", null, x.texto)), ...puntos.map((p) => h("p", null, p.texto))),
    );
  } else partes.push(h("p.frase", null, "Aún no hay resumen de hoy."));

  const urgentes = d.pendientes.filter((p) => !p.hecho && p.limite && faltan(p.limite) <= 0);
  const deHoy = citas(d).filter((c) => c.dia === diaLocal());
  return [
    h("a.toca.enlace", { href: "raspberry/", onclick: sinDashboard }, icono("raspberry", 22), h("span", null, "Dashboard de la Raspberry"), icono("derecha", 20)),
    h("section", null, ...partes),
    seccion("Por hacer", urgentes.length, urgentes.length ? lista(urgentes.map(filaPendiente)) : vacio("Nada vence hoy", "Lo que tenga fecha de hoy, o ya haya vencido, aparecerá aquí.")),
    deHoy.length > 0 && seccion("En tu agenda", 0, lista(deHoy.map(filaCita))),
    d.habitos.length > 0 &&
      seccion(
        "Rutina",
        `${d.habitos.filter((x) => x.hecho).length} de ${d.habitos.length}`,
        lista(
          d.habitos.map((x) =>
            h(
              "li.fila",
              null,
              marca(x.hecho, `${x.nombre}, hoy`, () => cambiar({ tipo: "habito_hecho", habito: x.id, dia: d.hoy, hecho: !x.hecho })),
              h("div.abre", null, h("span.titulo", null, x.nombre), x.hora && h("span.dato", null, hora(`${d.hoy}T${x.hora}`))),
            ),
          ),
        ),
      ),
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

function agenda(d) {
  const todas = citas(d);
  for (const p of d.pendientes) {
    if (!p.hecho && p.limite && faltan(p.limite) >= 0 && faltan(p.limite) <= 14) todas.push({ dia: p.limite, hora: "", titulo: p.titulo, dato: "Pendiente" });
  }
  if (!todas.length) return [vacio("Dos semanas libres", "Aquí verás tus eventos, pagos y pendientes de los próximos 14 días.")];
  todas.sort((a, b) => a.hora.localeCompare(b.hora));
  return [...new Set(todas.map((c) => c.dia))].sort().map((dia) => seccion(nombreDia(dia), 0, lista(todas.filter((c) => c.dia === dia).map(filaCita))));
}

/** Correo desplegado; uno a la vez. */
let abierto = 0;
function correo(d) {
  if (!d.correos.length) return [vacio("Correo al día", "Aquí verás los correos que la app reconoce: pagos, paquetes, citas y seguridad.")];
  const fila = (c) =>
    h(
      "li.correo",
      null,
      h(
        "button.toca",
        { "aria-expanded": String(abierto === c.id), onclick: () => ((abierto = abierto === c.id ? 0 : c.id), pintar()) },
        h("span.arriba", null, h("span.titulo", null, remitente(c.remitente)), h("span.dato", null, llego(c.fecha))),
        h("span.dato", null, c.limite && h("b", null, `${cuando(c.limite)} · `), c.asunto),
      ),
      abierto === c.id &&
        h(
          "div.dentro",
          null,
          h("p", null, c.reservado ? "Es un correo de acceso o contraseña. Su contenido no se muestra aquí." : c.extracto || "Este correo no trae un texto corto. Ábrelo en Gmail."),
          h(
            "div.par",
            null,
            !c.conPendiente && h("button.boton", { onclick: () => cambiar({ tipo: "correo_pendiente", correo: c.id }) && avisar("Se agregó a tus pendientes") }, "Hacer pendiente"),
            h(
              "button.boton",
              {
                onclick: () => {
                  if (cambiar({ tipo: "correo_atendido", correo: c.id, atendido: true })) avisar("Atendido", () => cambiar({ tipo: "correo_atendido", correo: c.id, atendido: false }));
                },
              },
              "Ya lo atendí",
            ),
          ),
        ),
    );
  const importantes = d.correos.filter((c) => c.importante);
  const otros = d.correos.filter((c) => !c.importante);
  return [
    importantes.length > 0 && seccion("Importante", importantes.length, lista(importantes.map(fila))),
    otros.length > 0 && seccion("Otros", otros.length, lista(otros.map(fila))),
  ];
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
const volver = () => h("a.volver", { href: "#pendientes", onclick: (e) => (e.preventDefault(), atras()) }, icono("izquierda", 20), "Volver");

/** Manda el código. Devuelve "" si quedó vinculado o el motivo por el que no. */
async function mandarCodigo(codigo) {
  try {
    const m = navigator.userAgent.match(/(Android|Windows|iPhone|iPad|Mac|Linux)/);
    const r = await pedir("vincular", { codigo, nombre: m ? m[1] : "" });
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

const PANTALLAS = { hoy: ["Hoy", hoy], pendientes: ["Pendientes", pendientes], agenda: ["Agenda", agenda], correo: ["Correo", correo] };
const actual = () => location.hash.slice(1) || "hoy";
const esFormulario = (r) => r === "nuevo" || r.startsWith("pendiente-");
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
  else cambiarPor("pendientes");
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
  } else if (conexion) e.replaceChildren(h("span", null, "Actualizando…"));
  else e.replaceChildren(h("span", null, `Actualizado a ${datosDe}`), boton("Actualizar"));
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
    main.replaceChildren(...formulario(d, ruta === "nuevo" ? 0 : Number(ruta.slice(10))).filter(Boolean));
    scrollTo(0, 0);
    if (ruta === "nuevo") main.querySelector("[name=titulo]").focus();
    return;
  }
  const [titulo, hacer] = PANTALLAS[ruta] || PANTALLAS.hoy;
  const conNuevo = hacer === hoy || hacer === pendientes;
  main.replaceChildren(
    h("header.cabeza", null, h("h1", null, titulo === "Hoy" ? mayuscula(F_LARGA.format(new Date()).replace(",", "")) : titulo), h("div.estado", { id: "estado" })),
    ...hacer(d).filter(Boolean),
    ...(conNuevo ? [h("button.boton.principal.nuevo", { onclick: () => ir("nuevo"), "aria-label": "Nuevo pendiente" }, icono("mas", 22), "Nuevo")] : []),
  );
  estado();
  const porAtender = d.correos.filter((c) => c.importante).length;
  const vencen = d.pendientes.filter((p) => !p.hecho && p.limite && faltan(p.limite) <= 0).length;
  barra.replaceChildren(
    ...Object.entries(PANTALLAS).map(([id, [nombre, f]]) => {
      const n = id === "correo" ? porAtender : id === "pendientes" ? vencen : 0;
      return h(
        "a",
        {
          href: `#${id}`,
          "aria-current": f === hacer ? "page" : null,
          onclick: (e) => {
            // Atrás siempre regresa a Hoy y de ahí sale, como en cualquier app de Android.
            e.preventDefault();
            if (id === actual()) return scrollTo(0, 0);
            if (actual() === "hoy") ir(id);
            else if (id === "hoy" && dentro()) history.back();
            else cambiarPor(id);
          },
        },
        h("span", null, icono(id)),
        nombre,
        n > 0 && h("b", { "aria-label": `${n} por atender` }, n),
      );
    }),
  );
  scrollTo(0, y);
}

addEventListener("popstate", pintar);
addEventListener("online", sincronizar);
let visto = Date.now();
document.addEventListener("visibilitychange", () => {
  // Al volver a la app, si pasó más de un minuto. Con la pantalla apagada no se pide nada.
  if (document.hidden) visto = Date.now();
  else if (Date.now() - visto > 60000 || cola.length || sinRed()) sincronizar();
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
else {
  pintar();
  sincronizar();
}
if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js").catch(() => {});
