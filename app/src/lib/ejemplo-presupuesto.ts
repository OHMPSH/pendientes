// Presupuesto de ejemplo en memoria (todo inventado), para la vista previa en el navegador.
import { enDias, haceDias } from "./ejemplo";
import type { Apartado, Cada, Deuda, Movimiento, Presupuesto, Suscripcion } from "./presupuesto";

const dia = (iso: string) => iso.slice(0, 10);
const p: Presupuesto = {
  salario: 900_000,
  cada: "quincena",
  apartados: [
    { id: 1, nombre: "Ahorro", clase: "ahorro", modo: "porcentaje", valor: 20 },
    { id: 2, nombre: "Suscripciones", clase: "suscripciones", modo: "automatico", valor: 0 },
    { id: 3, nombre: "Deudas", clase: "deudas", modo: "automatico", valor: 0 },
    { id: 4, nombre: "Casa y servicios", clase: "gasto", modo: "monto", valor: 450_000 },
    { id: 5, nombre: "Comida", clase: "gasto", modo: "monto", valor: 320_000 },
    { id: 6, nombre: "Transporte", clase: "gasto", modo: "monto", valor: 120_000 },
  ],
  suscripciones: [
    { id: 1, nombre: "Películas", monto: 21_900, cada: 1, unidad: "mes", proximo: dia(enDias(5)), avisar: [7, 3, 1], cancelar: false },
    { id: 2, nombre: "Gimnasio", monto: 49_950, cada: 1, unidad: "mes", proximo: dia(enDias(12)), avisar: [3, 1], cancelar: false },
    { id: 3, nombre: "Almacenamiento", monto: 95_000, cada: 1, unidad: "anio", proximo: dia(enDias(200)), avisar: [30, 7], cancelar: true },
  ],
  deudas: [
    { id: 1, nombre: "Tarjeta de crédito", total: 850_000, pago: 150_000, dia: 28 },
    { id: 2, nombre: "Laptop", total: 1_200_000, pago: 100_000, dia: 10 },
  ],
  movimientos: [
    { id: 1, dia: dia(haceDias(0)), tipo: "egreso", monto: 38_250, concepto: "Despensa", apartadoId: 5, deudaId: null, suscripcionId: null },
    { id: 2, dia: dia(haceDias(2)), tipo: "egreso", monto: 150_000, concepto: "Abono a tarjeta", apartadoId: 3, deudaId: 1, suscripcionId: null },
    { id: 3, dia: dia(haceDias(3)), tipo: "egreso", monto: 135_000, concepto: "Gasolina y casetas", apartadoId: 6, deudaId: null, suscripcionId: null },
    { id: 4, dia: dia(haceDias(6)), tipo: "ingreso", monto: 900_000, concepto: "Sueldo", apartadoId: null, deudaId: null, suscripcionId: null },
    { id: 5, dia: dia(haceDias(6)), tipo: "egreso", monto: 180_000, concepto: "Ahorro", apartadoId: 1, deudaId: null, suscripcionId: null },
    { id: 6, dia: dia(haceDias(40)), tipo: "egreso", monto: 150_000, concepto: "Abono a tarjeta", apartadoId: 3, deudaId: 1, suscripcionId: null },
  ],
};

function guardar<T extends { id: number | null }>(lista: T[], x: T): number {
  if (x.id !== null) {
    lista[lista.findIndex((y) => y.id === x.id)] = { ...x };
    return x.id;
  }
  const id = Math.max(0, ...lista.map((y) => y.id ?? 0)) + 1;
  lista.push({ ...x, id });
  return id;
}
function quitar(lista: { id: number | null }[], id: number) {
  const i = lista.findIndex((x) => x.id === id);
  if (i < 0) throw new Error("Eso ya no existe.");
  lista.splice(i, 1);
}

export async function presupuesto(): Promise<Presupuesto> {
  p.movimientos.sort((a, b) => b.dia.localeCompare(a.dia) || b.id! - a.id!);
  p.suscripciones.sort((a, b) => a.proximo.localeCompare(b.proximo));
  return structuredClone(p);
}
export async function guardarSalario(salario: number, cada: Cada): Promise<void> {
  Object.assign(p, { salario, cada });
}
export const guardarApartado = async (a: Apartado): Promise<number> => guardar(p.apartados, a);
export const eliminarApartado = async (id: number): Promise<void> => quitar(p.apartados, id);
export const guardarSuscripcion = async (s: Suscripcion): Promise<number> => guardar(p.suscripciones, s);
export const eliminarSuscripcion = async (id: number): Promise<void> => quitar(p.suscripciones, id);
export const guardarDeuda = async (d: Deuda): Promise<number> => guardar(p.deudas, d);
export const eliminarDeuda = async (id: number): Promise<void> => quitar(p.deudas, id);
export const guardarMovimiento = async (m: Movimiento): Promise<number> =>
  guardar(p.movimientos, m.deudaId ? { ...m, apartadoId: 3 } : m);
export const eliminarMovimiento = async (id: number): Promise<void> => quitar(p.movimientos, id);
