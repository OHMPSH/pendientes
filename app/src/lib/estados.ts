// Color de cada estado (variables CSS de temas.css) y su orden en el embudo.
import type { Estado } from "./tipos";

export function colorEstado(e: Estado): string {
  switch (e) {
    case "Postulado":
    case "Postulado (antes)":
      return "var(--estado-postulado)";
    case "Solicitado":
      return "var(--estado-solicitado)";
    case "CV Visto":
      return "var(--estado-cvvisto)";
    case "En proceso":
      return "var(--estado-enproceso)";
    case "Test pendiente":
      return "var(--estado-test)";
    case "Finalista":
      return "var(--estado-finalista)";
    default:
      return "var(--estado-cerrada)";
  }
}

/** Etapas del embudo, en orden. Postulado agrupa Postulado (antes) y Solicitado. */
export const ETAPAS: { nombre: string; estados: Estado[] }[] = [
  { nombre: "Postuladas", estados: ["Postulado", "Postulado (antes)", "Solicitado"] },
  { nombre: "CV visto", estados: ["CV Visto"] },
  { nombre: "En proceso", estados: ["En proceso"] },
  { nombre: "Evaluación", estados: ["Test pendiente"] },
  { nombre: "Finalista", estados: ["Finalista"] },
];
