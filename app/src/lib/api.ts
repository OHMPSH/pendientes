// Única puerta a los datos. En la etapa 3a responde siempre con datos de ejemplo
// (en memoria); en la 3b, dentro de Tauri, llamará a los comandos de la app.

import * as ej from "./ejemplo";
import type {
  Ajustes,
  Cambio,
  Estado,
  Pendiente,
  PendienteNuevo,
  Resumen,
  ResultadoAsignar,
  Revision,
  Vacante,
} from "./tipos";

const esCierre = (e: Estado | null) => e === "Finalizado" || e === "Rechazado";
const hoy = () => new Date().toISOString().slice(0, 10);

export async function vacantes(): Promise<Vacante[]> {
  return ej.vacantes;
}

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
  const nuevo: Pendiente = { ...p, id: Math.max(0, ...ej.pendientes.map((x) => x.id)) + 1, hecho: false };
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
  if (i >= 0) ej.revisiones.splice(i, 1);
}

export async function resumen(): Promise<Resumen> {
  const porEstado: Partial<Record<Estado, number>> = {};
  for (const v of ej.vacantes) if (v.activa) porEstado[v.estado] = (porEstado[v.estado] ?? 0) + 1;
  const abiertos = ej.pendientes.filter((p) => !p.hecho);
  const recientes = ej.vacantes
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
    activas: ej.vacantes.filter((v) => v.activa).length,
    cerradas: ej.vacantes.filter((v) => !v.activa).length,
    evaluaciones: abiertos.filter((p) => p.prioridad === 3),
    vencidos: abiertos.filter((p) => p.limite !== null && p.limite < hoy()),
    recientes,
    porRevisar: ej.revisiones.length,
    ultimaRevision: ej.ultimaRevision,
  };
}

export async function ajustes(): Promise<Ajustes> {
  return ej.ajustes;
}

export async function guardarAjustes(a: Ajustes): Promise<void> {
  Object.assign(ej.ajustes, a);
}

/** Lanza una corrida del motor (en 3a solo simula la espera). */
export async function revisarAhora(): Promise<void> {
  await new Promise((ok) => setTimeout(ok, 1200));
}

export async function abrirExcel(): Promise<void> {}
