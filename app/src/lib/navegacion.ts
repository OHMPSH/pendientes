// Módulos del centro personal y sus vistas (sin router: el riel cambia el estado).
import type { NombreIcono } from "./iconos";

export type Modulo = "hoy" | "correo" | "pendientes" | "postulaciones" | "deseos" | "rutina" | "calendario" | "ajustes";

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
  /** Degradado del icono; el primero también tiñe el fondo. */
  color: [string, string];
  vistas: Vista[];
}

export const COLOR_LISTA: Record<string, string> = { Personal: "#ff8ad8", Casa: "#ffb547", Trabajo: "#7c8cff" };
export const COLOR_CALENDARIO: Record<string, string> = {
  personal: "#ff8ad8",
  trabajo: "#5fc8ff",
  postulaciones: "#a38bff",
};

export const MODULOS: DefModulo[] = [
  { id: "hoy", nombre: "Hoy", icono: "sol", color: ["#ffc35a", "#ff7a3d"], vistas: [] },
  {
    id: "correo",
    nombre: "Correo",
    icono: "correo",
    color: ["#5fb6ff", "#2f63ff"],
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
    color: ["#ff7d93", "#e5384f"],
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
    color: ["#b39bff", "#6a46ff"],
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
    color: ["#ff9be0", "#c13dff"],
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
    color: ["#6ff0ad", "#13a866"],
    vistas: [
      { id: "hoy", nombre: "Hoy", icono: "hoy" },
      { id: "habitos", nombre: "Mis hábitos", icono: "rutina" },
    ],
  },
  {
    id: "calendario",
    nombre: "Calendario",
    icono: "calendario",
    color: ["#5ff0e8", "#1594c9"],
    vistas: [
      { id: "todos", nombre: "Todos", icono: "calendario" },
      { id: "personal", nombre: "Personal", color: COLOR_CALENDARIO.personal, grupo: "Calendarios" },
      { id: "trabajo", nombre: "Trabajo", color: COLOR_CALENDARIO.trabajo, grupo: "Calendarios" },
      { id: "postulaciones", nombre: "Postulaciones", color: COLOR_CALENDARIO.postulaciones, grupo: "Calendarios" },
    ],
  },
  { id: "ajustes", nombre: "Ajustes", icono: "ajustes", color: ["#a6adc8", "#596080"], vistas: [] },
];

export const modulo = (id: Modulo) => MODULOS.find((m) => m.id === id)!;

/** Color e icono de cada categoría de correo. */
export const CATEGORIA: Record<string, { nombre: string; icono: NombreIcono; color: [string, string] }> = {
  pago: { nombre: "Pago", icono: "pago", color: ["#ffc35a", "#ff8a3d"] },
  paquete: { nombre: "Paquete", icono: "paquete", color: ["#c9a27a", "#8a5a33"] },
  cita: { nombre: "Cita", icono: "cita", color: ["#5ff0e8", "#1594c9"] },
  seguridad: { nombre: "Seguridad", icono: "seguridad", color: ["#ff7d93", "#d12f55"] },
  postulacion: { nombre: "Postulación", icono: "postulaciones", color: ["#b39bff", "#6a46ff"] },
};
