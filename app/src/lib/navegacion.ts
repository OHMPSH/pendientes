// Pantallas de la app (sin router: la barra lateral cambia el estado).
import type { NombreIcono } from "./iconos";

export type Pantalla = "inicio" | "postulaciones" | "pendientes" | "revisar" | "ajustes";

export const SECCIONES: { id: Pantalla; nombre: string; icono: NombreIcono }[] = [
  { id: "inicio", nombre: "Inicio", icono: "inicio" },
  { id: "postulaciones", nombre: "Postulaciones", icono: "postulaciones" },
  { id: "pendientes", nombre: "Pendientes", icono: "pendientes" },
  { id: "revisar", nombre: "Por revisar", icono: "revisar" },
];
