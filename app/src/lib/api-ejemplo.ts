// Datos de ejemplo en memoria: lo que responde `api.ts` fuera de Tauri (vista previa
// en el navegador), para revisar el diseño sin tocar datos reales.

import * as ej from "./ejemplo";
import * as per from "./ejemplo-personal";
import { diaLocal } from "./texto";
import type {
  Ajustes,
  Correo,
  Accesos,
  ModoTrabajo,
  Deseo,
  DeseoNuevo,
  Calendario,
  CalendarioCuenta,
  Evento,
  Habito,
  HabitoNuevo,
  Cambio,
  Estado,
  EstadoApp,
  EstadoClaude,
  EstadoRaspberry,
  Telefono,
  Falla,
  Monitoreo,
  Pendiente,
  PendienteNuevo,
  Resumen,
  ResumenDia,
  ResultadoAsignar,
  Revision,
  Vacante,
} from "./tipos";

export * from "./ejemplo-presupuesto";

const esCierre = (e: Estado | null) => e === "Finalizado" || e === "Rechazado";
const hoy = () => diaLocal();

/** En el navegador siempre hay datos. */
export async function estadoApp(): Promise<EstadoApp> {
  return { listo: true, error: null, prueba: false };
}

/** Con trabajo, solo las que pagan más; los sueldos de ejemplo son "$18,000" o "A convenir". */
function postulaciones(): Vacante[] {
  const { conTrabajo, sueldoMinimo, sueldoActual } = ej.modoTrabajo;
  if (!conTrabajo) return ej.vacantes;
  return ej.vacantes.filter((v) => Number(v.sueldo.replace(/\D/g, "")) * 100 > (sueldoMinimo ?? sueldoActual));
}

export async function vacantes(): Promise<Vacante[]> {
  return postulaciones();
}

export async function accesos(id: number): Promise<Accesos> {
  const ultimo = (await historial(id)).filter((h) => h.origen === "correo").at(-1);
  return { correo: ultimo ? { id: 1, asunto: ultimo.detalle, fecha: ultimo.fecha } : null, pagina: true };
}

export async function abrirPlataforma(_id: number): Promise<void> {}

export async function historial(id: number): Promise<Cambio[]> {
  const v = ej.vacantes.find((x) => x.id === id);
  return v ? ej.historialDe(v) : [];
}

export async function pendientes(): Promise<Pendiente[]> {
  return ej.pendientes;
}

export async function guardarPendiente(p: PendienteNuevo | Pendiente): Promise<Pendiente> {
  if ("id" in p) {
    const i = ej.pendientes.findIndex((x) => x.id === p.id);
    ej.pendientes[i] = p;
    return p;
  }
  const nuevo: Pendiente = {
    ...p,
    id: Math.max(0, ...ej.pendientes.map((x) => x.id)) + 1,
    hecho: false,
    origen: "manual",
  };
  ej.pendientes.unshift(nuevo);
  return nuevo;
}

export async function porRevisar(): Promise<Revision[]> {
  return ej.revisiones;
}

export async function asignar(evento: number, fila: number): Promise<ResultadoAsignar> {
  const i = ej.revisiones.findIndex((r) => r.id === evento);
  const rev = ej.revisiones[i];
  const v = ej.vacantes.find((x) => x.fila === fila);
  if (!rev || !v) throw new Error("No se encontró el correo o la fila.");
  if (!v.activa) throw new Error(`La fila ${fila} ya está cerrada en el Excel.`);
  ej.revisiones.splice(i, 1);
  if (rev.estado) {
    v.estado = rev.estado;
    v.activa = !esCierre(rev.estado);
  }
  return { estado: rev.estado, escritoEnExcel: esCierre(rev.estado), enEspera: false };
}

export async function descartar(evento: number): Promise<void> {
  const i = ej.revisiones.findIndex((r) => r.id === evento);
  if (i >= 0) descartadas.push({ i, r: ej.revisiones.splice(i, 1)[0] });
}

export async function descartarTodos(eventos: number[]): Promise<number[]> {
  const estan = eventos.filter((id) => ej.revisiones.some((r) => r.id === id));
  for (const id of estan) await descartar(id);
  return estan;
}

const descartadas: { i: number; r: Revision }[] = [];
export async function recuperar(evento: number, motivo: Revision["motivo"]): Promise<void> {
  const i = descartadas.findIndex((d) => d.r.id === evento);
  if (i < 0) throw new Error("Ese correo no se puede recuperar.");
  const [d] = descartadas.splice(i, 1);
  ej.revisiones.splice(d.i, 0, { ...d.r, motivo });
}

function quitarDe(lista: { id: number }[], id: number) {
  const i = lista.findIndex((x) => x.id === id);
  if (i < 0) throw new Error("Eso ya no existe.");
  lista.splice(i, 1);
}
export const eliminarPendiente = async (id: number): Promise<void> => quitarDe(ej.pendientes, id);
export const eliminarDeseo = async (id: number): Promise<void> => quitarDe(per.deseos, id);
export const eliminarHabito = async (id: number): Promise<void> => quitarDe(per.habitos, id);

export async function resumen(): Promise<Resumen> {
  const porEstado: Partial<Record<Estado, number>> = {};
  for (const v of postulaciones()) if (v.activa) porEstado[v.estado] = (porEstado[v.estado] ?? 0) + 1;
  const abiertos = ej.pendientes.filter((p) => !p.hecho);
  const recientes = postulaciones()
    .filter((v) => v.estado !== "Postulado" && v.estado !== "Postulado (antes)")
    .sort((a, b) => b.actualizado.localeCompare(a.actualizado))
    .slice(0, 6)
    .map((v) => ({
      vacante: v.puesto,
      empresa: v.empresa,
      anterior: (v.activa ? "Postulado" : "CV Visto") as Estado,
      nuevo: v.estado,
      fecha: v.actualizado,
    }));
  return {
    nombre: "Alex",
    porEstado,
    activas: postulaciones().filter((v) => v.activa).length,
    cerradas: postulaciones().filter((v) => !v.activa).length,
    evaluaciones: abiertos.filter((p) => p.prioridad === 3),
    vencidos: abiertos.filter((p) => p.limite !== null && p.limite < hoy()),
    recientes,
    porRevisar: ej.revisiones.length,
    conTrabajo: ej.modoTrabajo.conTrabajo,
    ultimaRevision: ej.ultimaRevision,
  };
}

export async function modoTrabajo(): Promise<ModoTrabajo> {
  return ej.modoTrabajo;
}

export async function guardarModoTrabajo(m: ModoTrabajo): Promise<void> {
  Object.assign(ej.modoTrabajo, m);
}

export async function ajustes(): Promise<Ajustes> {
  return ej.ajustes;
}

export async function guardarAjustes(a: Ajustes): Promise<void> {
  Object.assign(ej.ajustes, a);
}

/** Lanza una corrida del motor (en 3a solo simula la espera). */
/** En el navegador no hay Google: conectar solo simula la espera. */
export async function conectarCuenta(): Promise<void> {
  await new Promise((r) => setTimeout(r, 600));
}

export async function posicionGmail(correo: string, posicion: number | null): Promise<void> {
  const c = ej.ajustes.cuentas.find((x) => x.correo === correo);
  if (c) c.posicion = posicion;
}

export async function quitarCuenta(correo: string): Promise<void> {
  ej.ajustes.cuentas = ej.ajustes.cuentas.filter((c) => c.correo !== correo);
}

export async function revisarAhora(): Promise<void> {
  await new Promise((ok) => setTimeout(ok, 1200));
}

export async function abrirExcel(): Promise<void> {}

// ---- Centro personal ----

export async function correos(): Promise<Correo[]> {
  return per.correos;
}

export async function atenderCorreo(id: number, atendido = true): Promise<void> {
  const c = per.correos.find((x) => x.id === id);
  if (c) c.atendido = atendido;
}

export async function correosConId(ids: number[]): Promise<Correo[]> {
  return per.correos.filter((c) => ids.includes(c.id));
}
export async function leerCorreo(id: number): Promise<void> {
  const c = per.correos.find((x) => x.id === id);
  if (c) c.leido = true;
}

/** Crea un pendiente con el asunto y la fecha límite del correo. */
export async function pendienteDeCorreo(id: number): Promise<Pendiente> {
  const c = per.correos.find((x) => x.id === id);
  if (!c) throw new Error("No se encontró el correo.");
  const nuevo = await guardarPendiente({
    titulo: c.asunto,
    detalle: c.remitente,
    limite: c.limite,
    prioridad: c.importante ? 3 : 2,
    lista: c.categoria === "postulacion" ? "Trabajo" : "Casa",
  });
  nuevo.origen = "correo";
  nuevo.correo = id;
  c.conPendiente = true;
  c.atendido = true;
  return nuevo;
}

export async function deseos(): Promise<Deseo[]> {
  return per.deseos;
}

export async function guardarDeseo(d: DeseoNuevo | Deseo): Promise<Deseo> {
  if ("id" in d) {
    const i = per.deseos.findIndex((x) => x.id === d.id);
    per.deseos[i] = d;
    return d;
  }
  const id = Math.max(0, ...per.deseos.map((x) => x.id)) + 1;
  const nuevo: Deseo = { ...d, id, cumplido: false, portada: id % 11 };
  per.deseos.unshift(nuevo);
  return nuevo;
}

export async function habitos(): Promise<Habito[]> {
  return per.habitos;
}

/** Marca o desmarca un hábito en un día (AAAA-MM-DD). */
export async function marcarHabito(id: number, dia: string): Promise<Habito> {
  const h = per.habitos.find((x) => x.id === id);
  if (!h) throw new Error("No se encontró el hábito.");
  h.hechos = h.hechos.includes(dia) ? h.hechos.filter((x) => x !== dia) : [...h.hechos, dia];
  return { ...h };
}

export async function guardarHabito(h: HabitoNuevo | Habito): Promise<Habito> {
  if ("id" in h) {
    const i = per.habitos.findIndex((x) => x.id === h.id);
    per.habitos[i] = h;
    return h;
  }
  const nuevo: Habito = { ...h, id: Math.max(0, ...per.habitos.map((x) => x.id)) + 1, hechos: [] };
  per.habitos.push(nuevo);
  return nuevo;
}

// Resumen de ejemplo (todo inventado). Tarda un poco, como el de verdad.
let claude: EstadoClaude = "desconectado";
let delDia: ResumenDia | null = null;
export async function resumenDia(): Promise<ResumenDia | null> {
  return delDia;
}
export async function actualizarResumen(): Promise<ResumenDia> {
  await new Promise((r) => setTimeout(r, 1500));
  delDia = {
    frase: "Hoy vence el recibo de luz y tienes una entrevista a las 11:30; lo demás puede esperar.",
    explicacion: [
      { texto: "La compañía de luz mandó tu recibo y vence hoy.", correos: [], importante: true },
      { texto: "Tu paquete de la tienda de electrónica llega hoy por la tarde; no tienes que hacer nada.", correos: [] },
    ],
    puntos: [
      { tipo: "pendiente", texto: "Renovar la credencial de la biblioteca: venció ayer.", correos: [] },
      { tipo: "cita", texto: "Entrevista por videollamada, hoy a las 11:30.", correos: [] },
      { tipo: "pago", texto: "El recibo de luz vence hoy.", correos: [], urgente: true },
      { tipo: "pago", texto: "Películas se cobra en una semana, el 2 ene: $139.", correos: [] },
      { tipo: "correo", texto: "Tu paquete de la tienda de electrónica llega hoy entre 14:00 y 18:00.", correos: [] },
      { tipo: "postulacion", texto: "Una empresa vio tu CV y otra te pide elegir horario para una llamada.", correos: [] },
    ],
    hecho: `${diaLocal()}T07:31:00`,
    conClaude: claude === "conectado",
    nota: null,
  };
  return delDia;
}
const raspberry: EstadoRaspberry = {
  configurada: true,
  sola: false,
  automatico: true,
  sinJuntar: [],
};
let telefonosEjemplo: Telefono[] = [{ id: 1, nombre: "Teléfono Android", detalle: "vinculado el 26 dic · entró el 26 dic" }];
export const telefonos = async (): Promise<Telefono[] | null> => telefonosEjemplo;
export const vincularTelefono = async () => "4821 0937";
export async function desvincularTelefono(id: number): Promise<void> {
  telefonosEjemplo = telefonosEjemplo.filter((t) => t.id !== id);
}
export async function estadoRaspberry(): Promise<EstadoRaspberry> {
  return raspberry;
}
export async function guardarAutomatico(activo: boolean): Promise<void> {
  raspberry.automatico = activo;
}
export async function vistoSinJuntar(): Promise<void> {
  raspberry.sinJuntar = [];
}
export async function ponerseAlDia(): Promise<void> {
  await new Promise((r) => setTimeout(r, 400));
}
let fallas: Falla[] = [
  { id: "tele-1", nombre: "Tele", detalle: "El vigilante de Tele no está activo", desde: `${hoy()}T11:30:04`, hasta: null },
  { id: "raspberry-1", nombre: "Raspberry", detalle: "Se apagó y volvió a encender", desde: `${hoy()}T09:40:03`, hasta: `${hoy()}T09:46:10` },
];
export const fallasRaspberry = async () => fallas;
export async function abrirDashboard(): Promise<void> {}
export async function vistoFallas(): Promise<void> {
  fallas = fallas.filter((f) => !f.hasta);
}
/** Una noche inventada, con un hueco de una hora. */
export async function monitoreo(): Promise<Monitoreo | null> {
  const local = (t: number) => new Date(t - new Date(t).getTimezoneOffset() * 60_000).toISOString().slice(0, 19);
  const fin = Date.now();
  const muestras = Array.from({ length: 120 }, (_, i) => ({ i, t: fin - (119 - i) * 300_000 }))
    .filter(({ i }) => i < 60 || i > 72)
    .map(({ i, t }) => ({
      hora: local(t),
      temperatura: 54 + 6 * Math.sin(i / 17) + (i % 5) * 0.3,
      procesador: i ? 1 + (i % 13 === 0 ? 34 : (i % 4) * 0.6) : null,
      memoria: 640 + (i % 9) * 12,
      ventilador: 3240 + (i % 7) * 8,
      encendidaHoras: 4 + i / 12,
      discoLibre: 40_700 - i,
      avisos: "0x0",
      teleAbierta: false,
      fallas: 0,
    }));
  const [a, m, d] = local(fin).slice(0, 10).split("-");
  return {
    ahora: local(fin),
    muestras,
    eventos: [{ hora: local(fin - 900_000), texto: "Pendientes: Resumen de la mañana listo." }],
    revisado: local(fin),
    reporte: `# Reporte de la Raspberry, ${d}/${m}/${a} 08:50\n\nPeriodo: 25/12 23:09 a 26/12 08:50, 107 muestras.\n\n## Problemas\n- Sin muestras de 03:55 a 05:00\n\n## Uso sin instalaciones\n- Muestras: 107\n- Temperatura: promedio 55.2 °C, mínimo 48.1 °C, máximo 60.6 °C a las 01:10\n\n## Sistema\n- Encendida sin interrupción: 14.7 h\n\n## Eventos\n- 26/12 07:00:12 Pendientes: Resumen de la mañana listo.\n`,
  };
}
export async function estadoClaude(): Promise<EstadoClaude> {
  return claude;
}
export async function conectarClaude(): Promise<void> {
  claude = "conectado";
}
export async function desconectarClaude(): Promise<void> {
  claude = "desconectado";
}

export async function eventos(): Promise<Evento[]> {
  return per.eventos;
}

export async function abrirCorreo(_id: number): Promise<void> {}
export async function abrirEvento(_enlace: string): Promise<void> {}

export async function calendarios(): Promise<CalendarioCuenta[]> {
  return per.calendarios.map((c) => ({ ...c }));
}

export async function configurarCalendario(id: number, grupo: Calendario, visible: boolean): Promise<void> {
  Object.assign(per.calendarios.find((c) => c.id === id)!, { grupo, visible });
}

/** Contadores del riel: correo importante sin atender, pendientes vencidos o de hoy, correos por revisar. */
export async function contadores(): Promise<Record<string, number>> {
  const h = hoy();
  return {
    correo: per.correos.filter((c) => c.importante && !c.atendido).length,
    pendientes: ej.pendientes.filter((p) => !p.hecho && p.limite !== null && p.limite <= h).length,
    postulaciones: ej.revisiones.length,
    raspberry: fallas.length,
  };
}

/** Contadores de las vistas de un módulo (barra secundaria). */
export async function contadoresVista(modulo: string): Promise<Record<string, number>> {
  const h = hoy();
  const n: Record<string, number> = {};
  const sumar = (k: string) => (n[k] = (n[k] ?? 0) + 1);
  if (modulo === "correo") {
    for (const c of per.correos) {
      if (c.atendido) continue;
      if (c.importante) sumar("importante");
      sumar(c.categoria);
      if (!c.leido) sumar(`cuenta-${c.cuenta}`);
    }
  } else if (modulo === "pendientes") {
    for (const p of ej.pendientes) {
      if (p.hecho) continue;
      sumar("todos");
      sumar(p.lista);
      if (p.limite && p.limite <= h) sumar("hoy");
      if (p.limite) sumar("programados");
      if (p.prioridad === 3) sumar("alta");
    }
  } else if (modulo === "postulaciones") {
    n.activas = postulaciones().filter((v) => v.activa).length;
    n.todas = postulaciones().length;
    n.revisar = ej.revisiones.length;
  } else if (modulo === "deseos") {
    for (const d of per.deseos) {
      if (d.cumplido) sumar("cumplidos");
      else {
        sumar("todos");
        sumar(d.tipo);
      }
    }
  } else if (modulo === "rutina") {
    const ahora = new Date();
    n.hoy = per.habitos.filter((x) => x.dias.includes(ahora.getDay()) && !x.hechos.includes(h)).length;
    n.habitos = per.habitos.length;
  }
  return n;
}
