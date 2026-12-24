// Cálculos de hábitos: si toca hoy, racha y mapa de constancia.
import { diaLocal } from "./texto";
import type { Habito } from "./tipos";

export const tocaEn = (h: Habito, d: Date) => h.dias.includes(d.getDay());
export const hechoEn = (h: Habito, d: Date) => h.hechos.includes(diaLocal(d));

/** Días seguidos cumplidos (solo cuentan los días que tocaba). Hoy sin marcar no rompe la racha. */
export function racha(h: Habito, hoy = new Date()): number {
  let n = 0;
  const d = new Date(hoy);
  if (tocaEn(h, d) && !hechoEn(h, d)) d.setDate(d.getDate() - 1);
  for (let i = 0; i < 366; i++, d.setDate(d.getDate() - 1)) {
    if (!tocaEn(h, d)) continue;
    if (!hechoEn(h, d)) break;
    n++;
  }
  return n;
}

export type Celda = { dia: string; toca: boolean; hecho: boolean; futuro: boolean };

/** Semanas completas (de domingo a sábado) que terminan en la semana actual. */
export function mapa(h: Habito, semanas = 12, hoy = new Date()): Celda[][] {
  const inicio = new Date(hoy);
  inicio.setDate(inicio.getDate() - inicio.getDay() - (semanas - 1) * 7);
  const hoyTxt = diaLocal(hoy);
  return Array.from({ length: semanas }, (_, s) =>
    Array.from({ length: 7 }, (_, i) => {
      const d = new Date(inicio);
      d.setDate(inicio.getDate() + s * 7 + i);
      const dia = diaLocal(d);
      return { dia, toca: tocaEn(h, d), hecho: h.hechos.includes(dia), futuro: dia > hoyTxt };
    }),
  );
}

/** Porcentaje cumplido de los días que tocaba en las últimas semanas. */
export function constancia(h: Habito, semanas = 12, hoy = new Date()): number {
  const celdas = mapa(h, semanas, hoy).flat().filter((c) => c.toca && !c.futuro);
  return celdas.length ? Math.round((celdas.filter((c) => c.hecho).length / celdas.length) * 100) : 0;
}

export const DIAS_CORTOS = ["Do", "Lu", "Ma", "Mi", "Ju", "Vi", "Sá"];
export const DIAS_LARGOS = ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"];

/** "Diario", "Lunes a viernes" o "lun, mié, vie". */
export function textoDias(dias: number[]): string {
  const s = [...dias].sort().join();
  if (s === "0,1,2,3,4,5,6") return "Diario";
  if (s === "1,2,3,4,5") return "Lunes a viernes";
  if (s === "0,6") return "Fines de semana";
  return [...dias].sort().map((d) => DIAS_LARGOS[d].slice(0, 3)).join(", ");
}
