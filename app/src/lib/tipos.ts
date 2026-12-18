// Tipos compartidos por la interfaz y la capa de datos.

export const ESTADOS = [
  "Postulado (antes)",
  "Postulado",
  "Solicitado",
  "CV Visto",
  "En proceso",
  "Test pendiente",
  "Finalista",
  "Finalizado",
  "Rechazado",
] as const;
export type Estado = (typeof ESTADOS)[number];

export const PLATAFORMAS = ["Computrabajo", "OCC", "LinkedIn", "Otra"] as const;
export type Plataforma = (typeof PLATAFORMAS)[number];

export interface Vacante {
  id: number;
  fila: number;
  puesto: string;
  empresa: string;
  plataforma: Plataforma;
  lugar: string;
  sueldo: string;
  modalidad: string;
  requisitos: string;
  estado: Estado;
  activa: boolean;
  notas: string;
  /** Fecha ISO del último cambio. */
  actualizado: string;
}

export type Origen = "correo" | "manual" | "excel";

export interface Cambio {
  fecha: string;
  anterior: Estado | null;
  nuevo: Estado;
  origen: Origen;
  /** Asunto del correo o descripción del cambio. */
  detalle: string;
}

export type Prioridad = 1 | 2 | 3;

export interface Pendiente {
  id: number;
  titulo: string;
  detalle: string;
  /** Fecha ISO (solo día) o null. */
  limite: string | null;
  prioridad: Prioridad;
  hecho: boolean;
}

export type PendienteNuevo = Omit<Pendiente, "id" | "hecho">;

export interface Sugerencia {
  fila: number;
  puesto: string;
  empresa: string;
  estado: Estado;
  activa: boolean;
}

export interface Revision {
  id: number;
  fecha: string;
  remitente: string;
  asunto: string;
  /** Estado que aplicaría el correo (null si solo informa). */
  estado: Estado | null;
  /** revisar = varias vacantes posibles; sin_coincidencia = ninguna en el Excel. */
  motivo: "revisar" | "sin_coincidencia";
  sugerencias: Sugerencia[];
}

export interface CambioReciente {
  vacante: string;
  empresa: string;
  anterior: Estado | null;
  nuevo: Estado;
  fecha: string;
}

export interface Resumen {
  nombre: string;
  /** Vacantes activas por estado. */
  porEstado: Partial<Record<Estado, number>>;
  activas: number;
  cerradas: number;
  evaluaciones: Pendiente[];
  vencidos: Pendiente[];
  recientes: CambioReciente[];
  porRevisar: number;
  ultimaRevision: string;
}

export interface Ajustes {
  horaResumen: string;
  rutaExcel: string;
  ntfyTema: string | null;
  arranqueWindows: boolean;
}

export interface ResultadoAsignar {
  estado: Estado | null;
  escritoEnExcel: boolean;
  enEspera: boolean;
}
