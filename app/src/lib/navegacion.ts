// Módulos del centro personal y sus vistas (sin router: el riel cambia el estado).
import type { NombreIcono } from "./iconos";

export type Modulo = "hoy" | "correo" | "pendientes" | "postulaciones" | "deseos" | "rutina" | "presupuesto" | "calendario" | "raspberry" | "ajustes";

/** Lo que se pulsó en otra pantalla, para abrir justo eso. */
export interface Foco {
  correo?: number;
  pendiente?: number;
  /** AAAA-MM-DD */
  dia?: string;
}
export type Ir = (m: Modulo, vista?: string, foco?: Foco) => void;

export interface Vista {
  id: string;
  nombre: string;
  icono?: NombreIcono;
  /** Color del punto (listas, cuentas, calendarios). */
  color?: string;
  /** Título del grupo al que pertenece dentro de la barra. */
  grupo?: string;
}

export interface DefModulo {
  id: Modulo;
  nombre: string;
  icono: NombreIcono;
  vistas: Vista[];
}

// Tonos apagados para distinguir listas y calendarios sin competir con el acento.
// Trabajo y Personal se ven igual en todos los módulos.
export const COLOR_LISTA: Record<string, string> = { Personal: "#c9a9b4", Casa: "#9fb4c7", Trabajo: "#b7a6d9" };
export const COLOR_CALENDARIO: Record<string, string> = {
  personal: "#c9a9b4",
  trabajo: "#b7a6d9",
  postulaciones: "#d8c3a5",
  pagos: "#e08e79",
  pendientes: "#9fb4c7",
};

export const MODULOS: DefModulo[] = [
  { id: "hoy", nombre: "Hoy", icono: "sol", vistas: [] },
  {
    id: "correo",
    nombre: "Correo",
    icono: "correo",
    vistas: [
      { id: "importante", nombre: "Importante", icono: "estrella" },
      { id: "pago", nombre: "Pagos", icono: "pago" },
      { id: "paquete", nombre: "Paquetes", icono: "paquete" },
      { id: "cita", nombre: "Citas", icono: "cita" },
      { id: "seguridad", nombre: "Seguridad", icono: "seguridad" },
    ],
  },
  {
    id: "pendientes",
    nombre: "Pendientes",
    icono: "pendientes",
    vistas: [
      { id: "hoy", nombre: "Hoy", icono: "hoy" },
      { id: "programados", nombre: "Programados", icono: "calendario" },
      { id: "todos", nombre: "Todos", icono: "todos" },
      { id: "alta", nombre: "Prioridad alta", icono: "prioridad" },
      { id: "hechos", nombre: "Hechos", icono: "check" },
      { id: "Personal", nombre: "Personal", color: COLOR_LISTA.Personal, grupo: "Mis listas" },
      { id: "Casa", nombre: "Casa", color: COLOR_LISTA.Casa, grupo: "Mis listas" },
      { id: "Trabajo", nombre: "Trabajo", color: COLOR_LISTA.Trabajo, grupo: "Mis listas" },
    ],
  },
  {
    id: "postulaciones",
    nombre: "Postulaciones",
    icono: "postulaciones",
    vistas: [
      { id: "resumen", nombre: "Resumen", icono: "resumen" },
      { id: "activas", nombre: "Activas", icono: "postulaciones" },
      { id: "todas", nombre: "Todas", icono: "todos" },
      { id: "revisar", nombre: "Por revisar", icono: "revisar" },
    ],
  },
  {
    id: "deseos",
    nombre: "Deseos",
    icono: "deseos",
    vistas: [
      { id: "todos", nombre: "Todos", icono: "deseos" },
      { id: "comprar", nombre: "Comprar", icono: "pago" },
      { id: "viaje", nombre: "Viajes", icono: "viaje" },
      { id: "aprender", nombre: "Aprender", icono: "aprender" },
      { id: "meta", nombre: "Metas", icono: "meta" },
      { id: "cumplidos", nombre: "Cumplidos", icono: "check" },
    ],
  },
  {
    id: "rutina",
    nombre: "Rutina",
    icono: "rutina",
    vistas: [
      { id: "hoy", nombre: "Hoy", icono: "hoy" },
      { id: "habitos", nombre: "Mis hábitos", icono: "rutina" },
    ],
  },
  {
    id: "presupuesto",
    nombre: "Presupuesto",
    icono: "presupuesto",
    vistas: [
      { id: "resumen", nombre: "Resumen", icono: "resumen" },
      { id: "suscripciones", nombre: "Suscripciones", icono: "rutina" },
      { id: "deudas", nombre: "Deudas", icono: "pago" },
      { id: "ahorro", nombre: "Ahorro", icono: "meta" },
      { id: "historial", nombre: "Historial", icono: "todos" },
    ],
  },
  {
    id: "calendario",
    nombre: "Calendario",
    icono: "calendario",
    vistas: [
      { id: "todos", nombre: "Todos", icono: "calendario" },
      { id: "pagos", nombre: "Pagos", color: COLOR_CALENDARIO.pagos, grupo: "Lo mío" },
      { id: "pendientes", nombre: "Pendientes", color: COLOR_CALENDARIO.pendientes, grupo: "Lo mío" },
      { id: "personal", nombre: "Personal", color: COLOR_CALENDARIO.personal, grupo: "Calendarios" },
      { id: "trabajo", nombre: "Trabajo", color: COLOR_CALENDARIO.trabajo, grupo: "Calendarios" },
      { id: "postulaciones", nombre: "Postulaciones", color: COLOR_CALENDARIO.postulaciones, grupo: "Calendarios" },
    ],
  },
  // Solo se ve si hay una en config.toml.
  { id: "raspberry", nombre: "Raspberry", icono: "raspberry", vistas: [] },
  { id: "ajustes", nombre: "Ajustes", icono: "ajustes", vistas: [] },
];

export const modulo = (id: Modulo) => MODULOS.find((m) => m.id === id)!;

/** Color e icono de cada categoría de correo. */
export const CATEGORIA: Record<string, { nombre: string; icono: NombreIcono }> = {
  pago: { nombre: "Pago", icono: "pago" },
  paquete: { nombre: "Paquete", icono: "paquete" },
  cita: { nombre: "Cita", icono: "cita" },
  seguridad: { nombre: "Seguridad", icono: "seguridad" },
  postulacion: { nombre: "Postulación", icono: "postulaciones" },
};
