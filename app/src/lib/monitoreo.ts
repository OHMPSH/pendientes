// Lee el reporte de la Raspberry (Markdown sencillo: «## título» y «- renglón»).
import type { Monitoreo } from "./tipos";

export interface Seccion {
  titulo: string;
  renglones: string[];
}

export function secciones(reporte: string): { titulo: string; periodo: string; lista: Seccion[] } {
  const salida = { titulo: "Reporte de la Raspberry", periodo: "", lista: [] as Seccion[] };
  for (const linea of reporte.split("\n").map((l) => l.trim())) {
    if (linea.startsWith("## ")) salida.lista.push({ titulo: linea.slice(3), renglones: [] });
    else if (linea.startsWith("# ")) salida.titulo = linea.slice(2);
    else if (linea.startsWith("- ")) salida.lista.at(-1)?.renglones.push(linea.slice(2));
    else if (linea && !salida.lista.length) salida.periodo = linea;
  }
  salida.lista = salida.lista.filter((s) => s.renglones.length);
  return salida;
}

/** Minutos desde la última muestra, según el reloj de la Raspberry. */
export function atraso(m: Monitoreo): number {
  const ultima = m.muestras.at(-1);
  return ultima ? Math.round((new Date(m.ahora).getTime() - new Date(ultima.hora).getTime()) / 60_000) : 0;
}

/** Lo que necesita atención ahora mismo. */
export function alertas(m: Monitoreo): string[] {
  const u = m.muestras.at(-1);
  if (!u) return [];
  const lista: string[] = [];
  if (atraso(m) > 11) lista.push(`Dejó de registrar hace ${atraso(m)} minutos.`);
  if (u.temperatura >= 75) lista.push(`Está muy caliente: ${u.temperatura.toFixed(1)} °C.`);
  if (u.avisos && u.avisos !== "0x0") lista.push("Tuvo un aviso de calor o de voltaje desde que se encendió.");
  if (u.fallas) lista.push(u.fallas === 1 ? "Hay 1 servicio con falla." : `Hay ${u.fallas} servicios con falla.`);
  return lista;
}

/** El reporte es de hoy si su título lleva la fecha de la Raspberry (DD/MM/AAAA). */
export function esDeHoy(titulo: string, ahora: string): boolean {
  const [a, m, d] = ahora.slice(0, 10).split("-");
  return titulo.includes(`${d}/${m}/${a}`);
}
