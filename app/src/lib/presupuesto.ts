// Tipos y cuentas del presupuesto. Todos los montos van en centavos.
import { corta, diaLocal } from "./texto";

export type Cada = "semana" | "quincena" | "mes";
export type Unidad = "semana" | "mes" | "anio";

export interface Apartado {
  id: number | null;
  nombre: string;
  clase: "gasto" | "ahorro" | "suscripciones" | "deudas";
  /** `automatico` = suma de sus suscripciones o deudas. */
  modo: "porcentaje" | "monto" | "automatico";
  valor: number;
}

export interface Suscripcion {
  id: number | null;
  nombre: string;
  monto: number;
  cada: number;
  unidad: Unidad;
  proximo: string;
  avisar: number[];
  /** Quiere cancelarla antes del próximo cobro. */
  cancelar: boolean;
}

export interface Deuda {
  id: number | null;
  nombre: string;
  total: number;
  pago: number;
  dia: number | null;
}

export interface Movimiento {
  id: number | null;
  dia: string;
  tipo: "ingreso" | "egreso";
  monto: number;
  concepto: string;
  apartadoId: number | null;
  deudaId: number | null;
  suscripcionId: number | null;
}

export interface Presupuesto {
  salario: number;
  cada: Cada;
  apartados: Apartado[];
  suscripciones: Suscripcion[];
  deudas: Deuda[];
  movimientos: Movimiento[];
}

/** Guarda algo y vuelve a leer el presupuesto. */
export type Hacer = (cambio: Promise<unknown>) => Promise<void>;

const enteros = new Intl.NumberFormat("es-MX", { style: "currency", currency: "MXN", maximumFractionDigits: 0 });
const exactos = new Intl.NumberFormat("es-MX", { style: "currency", currency: "MXN" });
/** "$350" o "$99.50". */
export const pesos = (centavos: number) => (centavos % 100 ? exactos : enteros).format(centavos / 100);

export const aCentavos = (n: number | null) => Math.round((n ?? 0) * 100);
export const aPesos = (c: number) => (c ? c / 100 : null);

export const salarioMensual = (p: Presupuesto) =>
  Math.round(p.salario * { semana: 52 / 12, quincena: 2, mes: 1 }[p.cada]);

/** Lo que cuesta al mes en promedio. */
export const alMes = (s: Suscripcion) =>
  Math.round((s.monto / s.cada) * { semana: 52 / 12, mes: 1, anio: 1 / 12 }[s.unidad]);

export const suma = <T>(lista: T[], de: (x: T) => number) => lista.reduce((n, x) => n + de(x), 0);

export const abonado = (p: Presupuesto, d: Deuda) => suma(p.movimientos.filter((m) => m.deudaId === d.id), (m) => m.monto);
export const saldo = (p: Presupuesto, d: Deuda) => Math.max(0, d.total - abonado(p, d));

/** Cuánto del salario le toca a un apartado cada mes. */
export function asignado(p: Presupuesto, a: Apartado): number {
  if (a.modo === "porcentaje") return Math.round((salarioMensual(p) * a.valor) / 100);
  if (a.modo === "monto") return a.valor;
  return a.clase === "suscripciones"
    ? suma(p.suscripciones.filter((s) => !s.cancelar), alMes)
    : suma(p.deudas, (d) => Math.min(d.pago, saldo(p, d)));
}

export const mesActual = () => diaLocal().slice(0, 7);
export const delMes = (p: Presupuesto, mes: string) => p.movimientos.filter((m) => m.dia.startsWith(mes));
export const total = (movs: Movimiento[], tipo: Movimiento["tipo"]) =>
  suma(movs.filter((m) => m.tipo === tipo), (m) => m.monto);

/** "Cada mes", "Cada 2 semanas". */
export function frecuencia(s: Suscripcion): string {
  const [uno, varios] = { semana: ["semana", "semanas"], mes: ["mes", "meses"], anio: ["año", "años"] }[s.unidad];
  return s.cada === 1 ? `Cada ${uno}` : `Cada ${s.cada} ${varios}`;
}

/** Fecha corta, con el año si no es el actual. */
export function fecha(dia: string): string {
  const t = corta(`${dia}T12:00:00`);
  return dia.slice(0, 4) === diaLocal().slice(0, 4) ? t : `${t} ${dia.slice(0, 4)}`;
}

const nombreMes = new Intl.DateTimeFormat("es-MX", { month: "long", year: "numeric" });
export function mesLargo(mes: string): string {
  const t = nombreMes.format(new Date(`${mes}-15T12:00:00`));
  return t.charAt(0).toUpperCase() + t.slice(1);
}

/** Próximo día de pago de una deuda (el último del mes si es más corto). */
export function proximoPago(dia: number, hoy = new Date()): string {
  const en = (m: number) => {
    const ultimo = new Date(hoy.getFullYear(), m + 1, 0).getDate();
    return diaLocal(new Date(hoy.getFullYear(), m, Math.min(dia, ultimo)));
  };
  const este = en(hoy.getMonth());
  return este >= diaLocal(hoy) ? este : en(hoy.getMonth() + 1);
}

/** Tonos apagados para distinguir apartados en la barra; el cobre es del ahorro. */
const TONOS = ["#e08e79", "#b7a6d9", "#c9a9b4", "#9fb4c7", "#d8c3a5", "#8fa9c9", "#a88f9a", "#a3b1c2"];
export const tono = (i: number) => TONOS[i % TONOS.length];
