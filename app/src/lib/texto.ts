// Utilidades de texto y fechas para la interfaz.

/** Minúsculas y sin acentos, para buscar sin importar cómo se escriba. */
export function normalizar(t: string): string {
  return t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
}

/** Separa «Google <aviso@google.com>» en nombre y dirección. */
export function separarRemitente(t: string): { nombre: string; direccion: string } {
  const m = t.match(/^\s*"?(.*?)"?\s*<([^<>]+)>\s*$/);
  if (!m) return { nombre: t.trim(), direccion: "" };
  return m[1] ? { nombre: m[1], direccion: m[2] } : { nombre: m[2], direccion: "" };
}

const fechaCorta = new Intl.DateTimeFormat("es-MX", { day: "numeric", month: "short" });
const fechaLarga = new Intl.DateTimeFormat("es-MX", { weekday: "long", day: "numeric", month: "long" });
const hora = new Intl.DateTimeFormat("es-MX", { hour: "numeric", minute: "2-digit" });

export const corta = (iso: string) => fechaCorta.format(new Date(iso)).replace(".", "");
export const larga = (d: Date) => {
  const t = fechaLarga.format(d);
  return t.charAt(0).toUpperCase() + t.slice(1);
};
export const horaDe = (iso: string) => hora.format(new Date(iso));

/** "hoy", "ayer", "hace 3 días", "mañana", "en 3 días" o la fecha corta. */
export function relativa(iso: string): string {
  const d = new Date(iso);
  const hoy = new Date();
  const dias = Math.round(
    (new Date(hoy.toDateString()).getTime() - new Date(d.toDateString()).getTime()) / 86_400_000,
  );
  if (dias === 0) return `hoy a las ${horaDe(iso)}`;
  if (dias === -1) return `mañana a las ${horaDe(iso)}`;
  if (dias < 0 && dias > -7) return `en ${-dias} días`;
  if (dias < 0) return corta(iso);
  if (dias === 1) return "ayer";
  if (dias < 7) return `hace ${dias} días`;
  return corta(iso);
}

/** Días hasta una fecha límite (negativo si ya pasó). */
export function diasHasta(dia: string): number {
  const hoy = new Date(new Date().toDateString()).getTime();
  return Math.round((new Date(`${dia}T00:00:00`).getTime() - hoy) / 86_400_000);
}

export function saludo(d = new Date()): string {
  const h = d.getHours();
  return h < 12 ? "Buenos días" : h < 19 ? "Buenas tardes" : "Buenas noches";
}

const pesos = new Intl.NumberFormat("es-MX", { style: "currency", currency: "MXN", maximumFractionDigits: 0 });
export const dinero = (n: number) => pesos.format(n);

/** Fecha local AAAA-MM-DD (sin el corrimiento de zona de toISOString). */
export function diaLocal(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** Si el texto es una fecha AAAA-MM-DD la muestra como "22 dic"; si no, lo deja igual. */
export function valorLegible(v: string): string {
  return /^\d{4}-\d{2}-\d{2}$/.test(v) ? corta(`${v}T12:00:00`) : v;
}

/** "1 pendiente", "3 pendientes". */
export const cuantos = (n: number, uno: string, varios: string) => `${n} ${n === 1 ? uno : varios}`;

/** "Hoy", "Mañana", "Venció ayer", "En 3 días" para una fecha límite. `tarde` = ya venció. */
export function cuandoVence(dia: string): { texto: string; tarde: boolean } {
  const d = diasHasta(dia);
  if (d < -1) return { texto: `Venció hace ${-d} días`, tarde: true };
  if (d === -1) return { texto: "Venció ayer", tarde: true };
  if (d === 0) return { texto: "Hoy", tarde: false };
  if (d === 1) return { texto: "Mañana", tarde: false };
  if (d < 7) return { texto: `En ${d} días`, tarde: false };
  return { texto: corta(`${dia}T12:00:00`), tarde: false };
}
