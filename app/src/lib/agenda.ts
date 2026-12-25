// Todo lo que tiene fecha en un solo calendario: eventos de Google, pagos y pendientes.
import * as api from "./api";
import type { Foco, Modulo } from "./navegacion";
import { pesos, proximoPago, saldo, type Deuda, type Presupuesto, type Suscripcion } from "./presupuesto";
import { diaLocal, separarRemitente } from "./texto";
import type { Correo, Evento, Pendiente } from "./tipos";

export type Grupo = Evento["calendario"] | "pagos" | "pendientes";

export interface Cita extends Omit<Evento, "id" | "calendario"> {
  id: string;
  calendario: Grupo;
  /** Lo que se muestra en lugar del horario: monto, lista. */
  nota?: string;
  /** Ya venció. */
  tarde?: boolean;
  /** Dónde se atiende. */
  abrir?: { modulo: Modulo; vista: string; foco?: Foco };
}

/** Cuántos meses adelante se muestran los cobros. */
const MESES = 12;

/** Suma meses a un día AAAA-MM-DD; si el mes es más corto, el último día. */
export function masMeses(dia: string, n: number): string {
  const [a, m, d] = dia.split("-").map(Number);
  const ultimo = new Date(a, m + n, 0).getDate();
  return diaLocal(new Date(a, m - 1 + n, Math.min(d, ultimo)));
}
function masDias(dia: string, n: number): string {
  const f = new Date(`${dia}T12:00:00`);
  f.setDate(f.getDate() + n);
  return diaLocal(f);
}

const todoElDia = (dia: string) => ({
  inicio: `${dia}T00:00:00`,
  fin: `${masDias(dia, 1)}T00:00:00`,
  todoElDia: true,
  lugar: "",
  enlace: "",
});

function deSuscripcion(s: Suscripcion, hasta: string): Cita[] {
  const base = { calendario: "pagos" as const, nota: `Pago de ${pesos(s.monto)}`, abrir: { modulo: "presupuesto" as const, vista: "suscripciones" } };
  if (s.cancelar) return [{ ...base, ...todoElDia(s.proximo), id: `s${s.id}`, titulo: `Cancelar ${s.nombre} antes de hoy` }];
  const citas: Cita[] = [];
  for (let i = 0; ; i++) {
    const paso = i * s.cada;
    const dia = s.unidad === "semana" ? masDias(s.proximo, 7 * paso) : masMeses(s.proximo, s.unidad === "mes" ? paso : 12 * paso);
    // El próximo se muestra siempre, aunque sea en más de un año.
    if (i > 0 && dia > hasta) return citas;
    citas.push({ ...base, ...todoElDia(dia), id: `s${s.id}-${dia}`, titulo: s.nombre });
  }
}

function deDeuda(p: Presupuesto, d: Deuda, hasta: string): Cita[] {
  let falta = saldo(p, d);
  if (!d.dia || falta === 0) return [];
  const citas: Cita[] = [];
  const primero = proximoPago(d.dia);
  // El mes que ya tiene un abono no se vuelve a pedir.
  const pagado = p.movimientos.some((m) => m.deudaId === d.id && m.dia.slice(0, 7) === primero.slice(0, 7));
  const [a, m] = primero.split("-").map(Number);
  for (let i = pagado ? 1 : 0; falta > 0; i++) {
    const ultimo = new Date(a, m + i, 0).getDate();
    const dia = diaLocal(new Date(a, m - 1 + i, Math.min(d.dia, ultimo)));
    if (dia > hasta) break;
    const pago = d.pago > 0 ? Math.min(d.pago, falta) : falta;
    citas.push({
      ...todoElDia(dia),
      id: `d${d.id}-${dia}`,
      titulo: d.nombre,
      calendario: "pagos",
      nota: `Pago de ${pesos(pago)}`,
      abrir: { modulo: "presupuesto", vista: "deudas" },
    });
    falta -= pago;
  }
  return citas;
}

/** En un mismo día van primero los pagos, luego los pendientes y al final los eventos. */
const turno = (c: Cita) => (c.calendario === "pagos" ? 0 : c.calendario === "pendientes" ? 1 : 2);

/** Junta todo, en orden. `hoy` se puede fijar para probar. */
export function juntar(eventos: Evento[], pendientes: Pendiente[], correos: Correo[], p: Presupuesto, hoy = diaLocal()): Cita[] {
  const hasta = masMeses(hoy, MESES);
  return [
    ...eventos.map((e): Cita => ({ ...e, id: `e${e.id}` })),
    ...pendientes
      .filter((x) => !x.hecho && x.limite)
      .map((x): Cita => ({
        ...todoElDia(x.limite!),
        id: `p${x.id}`,
        titulo: x.titulo,
        calendario: "pendientes",
        nota: x.lista,
        tarde: x.limite! < hoy,
        abrir: { modulo: "pendientes", vista: "todos", foco: { pendiente: x.id } },
      })),
    // Correos con fecha límite que aún no son un pendiente.
    ...correos
      .filter((c) => c.limite && !c.atendido && !c.conPendiente)
      .map((c): Cita => ({
        ...todoElDia(c.limite!),
        id: `c${c.id}`,
        titulo: c.categoria === "pago" ? separarRemitente(c.remitente).nombre : c.asunto,
        calendario: c.categoria === "pago" ? "pagos" : "pendientes",
        nota: c.categoria === "pago" ? ["Pago", c.datos[0]?.valor].filter(Boolean).join(" de ") : "Llegó por correo",
        tarde: c.limite! < hoy,
        abrir: { modulo: "correo", vista: "importante", foco: { correo: c.id } },
      })),
    ...p.suscripciones.flatMap((s) => deSuscripcion(s, hasta)),
    ...p.deudas.flatMap((d) => deDeuda(p, d, hasta)),
  ].sort((a, b) => a.inicio.slice(0, 10).localeCompare(b.inicio.slice(0, 10)) || turno(a) - turno(b) || a.inicio.localeCompare(b.inicio));
}

/** Pendientes abiertos que no tienen día: se listan aparte. */
export const sinFecha = async (): Promise<Pendiente[]> => (await api.pendientes()).filter((x) => !x.hecho && !x.limite);

export async function agenda(): Promise<Cita[]> {
  const [e, p, c, pr] = await Promise.all([api.eventos(), api.pendientes(), api.correos(), api.presupuesto()]);
  return juntar(e, p, c, pr);
}
