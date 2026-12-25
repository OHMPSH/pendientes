// Qué días ocupa un evento y cómo se dice su horario. Las fechas vienen en hora local
// ("AAAA-MM-DDTHH:MM:SS"), así que se comparan como texto.

import { diaLocal, diasHasta, horaDe, relativa } from "./texto";
import type { Evento } from "./tipos";

/** Lo que hace falta para ubicar algo en un día; sirve para eventos, pagos y pendientes. */
type ConFecha = Pick<Evento, "inicio" | "fin" | "todoElDia">;

const diaDe = (iso: string) => iso.slice(0, 10);

/** Último día que ocupa: terminar a las 00:00 no cuenta como otro día. */
function ultimoDia(e: ConFecha): string {
  const fin = diaDe(e.fin);
  if (fin === diaDe(e.inicio) || !e.fin.endsWith("T00:00:00")) return fin;
  const d = new Date(`${fin}T12:00:00`);
  d.setDate(d.getDate() - 1);
  return diaLocal(d);
}

export const ocurreEn = (e: ConFecha, dia: string) => diaDe(e.inicio) <= dia && dia <= ultimoDia(e);

/** Eventos de un día: primero los de todo el día, luego por hora. */
export const delDia = <T extends ConFecha>(eventos: T[], dia: string) =>
  eventos
    .filter((e) => ocurreEn(e, dia))
    .sort((a, b) => Number(b.todoElDia) - Number(a.todoElDia) || a.inicio.localeCompare(b.inicio));

/** Horario visto desde `dia`: "Todo el día", "11:30 a 12:30", "Desde las 22:00", "Hasta las 2:00". */
export function horario(e: ConFecha, dia: string): string {
  const empieza = diaDe(e.inicio) === dia;
  const termina = ultimoDia(e) === dia;
  if (e.todoElDia || (!empieza && !termina)) return "Todo el día";
  if (!termina) return `Desde las ${horaDe(e.inicio)}`;
  if (!empieza) return `Hasta las ${horaDe(e.fin)}`;
  return e.inicio === e.fin ? horaDe(e.inicio) : `${horaDe(e.inicio)} a ${horaDe(e.fin)}`;
}

/** Cuándo es, para la lista de próximos. */
export function cuando(e: ConFecha): string {
  const dias = diasHasta(diaDe(e.inicio));
  if (dias < 0) return "en curso";
  if (e.todoElDia && dias === 0) return "hoy, todo el día";
  if (e.todoElDia && dias === 1) return "mañana, todo el día";
  return relativa(e.inicio);
}
