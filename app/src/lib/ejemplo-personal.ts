// Datos de ejemplo del centro personal: correo, deseos, rutina y calendario.
// Todo inventado (remitentes, montos y personas), igual en cada carga.

import { azar, enDias, haceDias, HOY } from "./ejemplo";
import { diaLocal } from "./texto";
import type { Correo, Deseo, Evento, Habito } from "./tipos";

const r = azar(24122026);
const dia = diaLocal;

export const correos: Correo[] = [
  {
    id: 1, cuenta: 2, categoria: "pago", remitente: "Luz del Valle", asunto: "Tu recibo de luz de diciembre ya está disponible",
    fecha: haceDias(0, 8), limite: enDias(4), importante: true, leido: false, atendido: false,
    extracto: "Hola, tu recibo del periodo 14 oct al 13 dic ya está listo. Consumo de 212 kWh. Paga antes de la fecha límite para evitar recargos.",
    datos: [{ etiqueta: "Monto", valor: "$486.00" }, { etiqueta: "Fecha límite", valor: enDias(4) }, { etiqueta: "Referencia", valor: "0457 1123 9902" }],
  },
  {
    id: 2, cuenta: 2, categoria: "pago", remitente: "Banco Andino", asunto: "Tu estado de cuenta de la tarjeta terminada en 4821",
    fecha: haceDias(1, 10), limite: enDias(2), importante: true, leido: true, atendido: false,
    extracto: "Tu estado de cuenta está listo. Saldo al corte $8,940.55. Pago mínimo $1,150.00. Para no generar intereses paga $8,940.55.",
    datos: [{ etiqueta: "Pago mínimo", valor: "$1,150.00" }, { etiqueta: "Para no generar intereses", valor: "$8,940.55" }, { etiqueta: "Fecha límite", valor: enDias(2) }],
  },
  {
    id: 3, cuenta: 2, categoria: "pago", remitente: "Fibra Hogar", asunto: "Tu factura de internet está lista",
    fecha: haceDias(3, 9), limite: enDias(9), importante: false, leido: true, atendido: false,
    extracto: "Tu servicio de 200 megas se renueva el próximo mes. Puedes pagar en tiendas de conveniencia o con domiciliación.",
    datos: [{ etiqueta: "Monto", valor: "$549.00" }, { etiqueta: "Fecha límite", valor: enDias(9) }],
  },
  {
    id: 4, cuenta: 3, categoria: "pago", remitente: "Streamflix", asunto: "Recibimos tu pago mensual",
    fecha: haceDias(5, 7), limite: null, importante: false, leido: true, atendido: true,
    extracto: "Gracias. Cobramos $219.00 a tu tarjeta terminada en 4821. Tu próximo cobro será el 13 de enero.",
    datos: [{ etiqueta: "Cobrado", valor: "$219.00" }, { etiqueta: "Próximo cobro", valor: "13 ene" }],
  },
  {
    id: 5, cuenta: 3, categoria: "paquete", remitente: "Envíos Rápidos", asunto: "Tu paquete está listo para recoger",
    fecha: haceDias(0, 9), limite: enDias(0), importante: true, leido: false, atendido: false,
    extracto: "Tu envío 7H2K-0091 llegó a la sucursal Centro. Tienes 5 días para recogerlo con identificación oficial.",
    datos: [{ etiqueta: "Estado", valor: "Listo para recoger" }, { etiqueta: "Guía", valor: "7H2K-0091" }, { etiqueta: "Sucursal", valor: "Centro, Av. Juárez 120" }],
  },
  {
    id: 6, cuenta: 3, categoria: "paquete", remitente: "Tienda Kappa", asunto: "Tu pedido de cautín y estación de soldadura va en camino",
    fecha: haceDias(1, 18), limite: enDias(1), importante: true, leido: true, atendido: false,
    extracto: "Tu pedido #48213 salió del almacén. Llega mañana entre 9:00 y 18:00.",
    datos: [{ etiqueta: "Estado", valor: "En camino, llega mañana" }, { etiqueta: "Pedido", valor: "#48213" }],
  },
  {
    id: 7, cuenta: 3, categoria: "paquete", remitente: "Mercado Sol", asunto: "Entregamos tu paquete",
    fecha: haceDias(4, 13), limite: null, importante: false, leido: true, atendido: true,
    extracto: "Tu compra de cable coaxial RG-6 (30 m) se entregó en recepción.",
    datos: [{ etiqueta: "Estado", valor: "Entregado" }],
  },
  {
    id: 8, cuenta: 2, categoria: "cita", remitente: "Clínica Dental Sonrisa", asunto: "Confirma tu cita del sábado a las 10:00",
    fecha: haceDias(1, 12), limite: enDias(1), importante: true, leido: false, atendido: false,
    extracto: "Te esperamos para tu limpieza dental. Responde SÍ para confirmar o llámanos para cambiar el horario.",
    datos: [{ etiqueta: "Cuándo", valor: "Sábado, 10:00" }, { etiqueta: "Dónde", valor: "Consultorio 3, Col. Roma" }],
  },
  {
    id: 9, cuenta: 2, categoria: "cita", remitente: "Taller Motor Fino", asunto: "Tu coche ya toca servicio de 20,000 km",
    fecha: haceDias(6, 11), limite: null, importante: false, leido: true, atendido: false,
    extracto: "Según nuestros registros tu auto ya está cerca del servicio. Agenda en línea y obtén 10% de descuento.",
    datos: [{ etiqueta: "Servicio", valor: "20,000 km" }],
  },
  {
    id: 10, cuenta: 2, categoria: "seguridad", remitente: "Cuenta de correo", asunto: "Nuevo inicio de sesión en Windows",
    fecha: haceDias(0, 7), limite: null, importante: true, leido: false, atendido: false,
    extracto: "Se inició sesión en tu cuenta desde un equipo Windows en Ciudad de México. Si fuiste tú, no tienes que hacer nada.",
    datos: [{ etiqueta: "Dispositivo", valor: "Windows, Edge" }, { etiqueta: "Lugar", valor: "Ciudad de México" }],
  },
  {
    id: 11, cuenta: 2, categoria: "seguridad", remitente: "Banco Andino", asunto: "Cambiaste tu contraseña de banca en línea",
    fecha: haceDias(8, 20), limite: null, importante: false, leido: true, atendido: true,
    extracto: "Tu contraseña se cambió correctamente. Si no reconoces este cambio, llama de inmediato.",
    datos: [{ etiqueta: "Cambio", valor: "Contraseña" }],
  },
  {
    id: 12, cuenta: 1, categoria: "postulacion", remitente: "Pandapé", asunto: "Inicia las evaluaciones para el puesto de Ingeniero de Implementación",
    fecha: haceDias(0, 10), limite: enDias(0), importante: true, leido: false, atendido: false,
    extracto: "Sistemas Lumen te invita a completar las evaluaciones. Tienes hasta hoy a las 23:59.",
    datos: [{ etiqueta: "Vacante", valor: "Ingeniero de Implementación" }, { etiqueta: "Fecha límite", valor: enDias(0) }],
  },
  {
    id: 13, cuenta: 1, categoria: "postulacion", remitente: "Nodo Central", asunto: "Entrevista técnica: Analista NOC",
    fecha: haceDias(2, 16), limite: enDias(2), importante: true, leido: true, atendido: false,
    extracto: "Te confirmamos la entrevista técnica por videollamada. Ten a la mano tu CV y una identificación.",
    datos: [{ etiqueta: "Cuándo", valor: "Domingo, 11:30" }, { etiqueta: "Dónde", valor: "Videollamada" }],
  },
];

export const deseos: Deseo[] = [
  { id: 1, nombre: "Audífonos con cancelación de ruido", tipo: "comprar", precio: 3200, enlace: "https://ejemplo.mx/audifonos", prioridad: 3, nota: "Esperar al Buen Fin o rebajas de enero.", cumplido: false, portada: 0 },
  { id: 2, nombre: "Viaje a Oaxaca", tipo: "viaje", precio: 9000, enlace: "", prioridad: 3, nota: "Semana Santa, 5 días.", cumplido: false, portada: 1 },
  { id: 3, nombre: "Curso CCNA", tipo: "aprender", precio: 1500, enlace: "https://ejemplo.mx/ccna", prioridad: 3, nota: "Sube mucho el perfil para NOC.", cumplido: false, portada: 2 },
  { id: 4, nombre: "Osciloscopio portátil", tipo: "comprar", precio: 6800, enlace: "https://ejemplo.mx/osciloscopio", prioridad: 2, nota: "", cumplido: false, portada: 3 },
  { id: 5, nombre: "Fondo de emergencia", tipo: "meta", precio: 30000, enlace: "", prioridad: 3, nota: "Tres meses de gastos.", cumplido: false, portada: 4 },
  { id: 6, nombre: "Conocer Japón", tipo: "viaje", precio: 45000, enlace: "", prioridad: 1, nota: "", cumplido: false, portada: 5 },
  { id: 7, nombre: "Monitor de 27 pulgadas", tipo: "comprar", precio: 4300, enlace: "https://ejemplo.mx/monitor", prioridad: 2, nota: "", cumplido: false, portada: 6 },
  { id: 8, nombre: "Inglés B2", tipo: "aprender", precio: null, enlace: "", prioridad: 2, nota: "Practicar 30 minutos diarios.", cumplido: false, portada: 7 },
  { id: 9, nombre: "Correr un 10K", tipo: "meta", precio: null, enlace: "", prioridad: 1, nota: "", cumplido: false, portada: 8 },
  { id: 10, nombre: "Multímetro de banco", tipo: "comprar", precio: 2450, enlace: "", prioridad: 1, nota: "", cumplido: false, portada: 9 },
  { id: 11, nombre: "Silla ergonómica", tipo: "comprar", precio: 3900, enlace: "", prioridad: 2, nota: "", cumplido: true, portada: 10 },
];

/** Días cumplidos de las últimas 12 semanas, con la constancia dada (0 a 1). */
function historialHabito(dias: number[], constancia: number): string[] {
  const hechos: string[] = [];
  for (let i = 84; i >= 1; i--) {
    const d = new Date(HOY);
    d.setDate(d.getDate() - i);
    if (dias.includes(d.getDay()) && r() < constancia) hechos.push(dia(d));
  }
  return hechos;
}
const TODOS = [0, 1, 2, 3, 4, 5, 6];
const LV = [1, 2, 3, 4, 5];

export const habitos: Habito[] = [
  { id: 1, nombre: "Inglés 30 minutos", dias: LV, hora: "19:00", color: "#5fb6ff", hechos: historialHabito(LV, 0.8) },
  { id: 2, nombre: "Ejercicio", dias: [1, 3, 5], hora: "07:00", color: "#6ff0ad", hechos: [...historialHabito([1, 3, 5], 0.7), dia(HOY)] },
  { id: 3, nombre: "Leer 20 páginas", dias: TODOS, hora: null, color: "#ff9be0", hechos: historialHabito(TODOS, 0.55) },
  { id: 4, nombre: "Postularme a 3 vacantes", dias: LV, hora: "10:00", color: "#b39bff", hechos: [...historialHabito(LV, 0.85), dia(HOY)] },
  { id: 5, nombre: "Tomar 2 litros de agua", dias: TODOS, hora: null, color: "#5ff0e8", hechos: historialHabito(TODOS, 0.65) },
  { id: 6, nombre: "Dormir antes de las 12", dias: TODOS, hora: "23:30", color: "#ffc35a", hechos: historialHabito(TODOS, 0.45) },
];

/** Fecha y hora ISO a d días de hoy. */
function a(d: number, h: number, m = 0): string {
  const x = new Date(HOY);
  x.setDate(x.getDate() + d);
  x.setHours(h, m, 0, 0);
  return x.toISOString();
}

export const eventos: Evento[] = [
  { id: 1, titulo: "Gimnasio", inicio: a(0, 7), fin: a(0, 8), calendario: "personal", lugar: "" },
  { id: 2, titulo: "Llamada con reclutadora de Faro Ingeniería", inicio: a(0, 11, 30), fin: a(0, 12), calendario: "postulaciones", lugar: "Teléfono" },
  { id: 3, titulo: "Clase de inglés", inicio: a(0, 19), fin: a(0, 20), calendario: "personal", lugar: "En línea" },
  { id: 4, titulo: "Limpieza dental", inicio: a(1, 10), fin: a(1, 11), calendario: "personal", lugar: "Clínica Dental Sonrisa" },
  { id: 5, titulo: "Entrevista técnica: Analista NOC", inicio: a(2, 11, 30), fin: a(2, 12, 30), calendario: "postulaciones", lugar: "Videollamada" },
  { id: 6, titulo: "Revisión de proyecto de antenas", inicio: a(3, 16), fin: a(3, 17), calendario: "trabajo", lugar: "" },
  { id: 7, titulo: "Cumpleaños de Ana", inicio: a(6, 0), fin: a(6, 23, 59), calendario: "personal", lugar: "" },
  { id: 8, titulo: "Cena de Navidad", inicio: a(6, 20), fin: a(6, 23), calendario: "personal", lugar: "Casa" },
  { id: 9, titulo: "Evaluación psicométrica", inicio: a(1, 9), fin: a(1, 10), calendario: "postulaciones", lugar: "En línea" },
  { id: 10, titulo: "Entrega de reporte semanal", inicio: a(-3, 12), fin: a(-3, 13), calendario: "trabajo", lugar: "" },
  { id: 11, titulo: "Taller de fibra óptica", inicio: a(-8, 10), fin: a(-8, 14), calendario: "trabajo", lugar: "Laboratorio" },
  { id: 12, titulo: "Pago de tarjeta", inicio: a(2, 9), fin: a(2, 9, 30), calendario: "personal", lugar: "" },
  { id: 13, titulo: "Año nuevo con la familia", inicio: a(13, 20), fin: a(13, 23, 59), calendario: "personal", lugar: "" },
  { id: 14, titulo: "Segunda entrevista: Sistemas Lumen", inicio: a(5, 13), fin: a(5, 14), calendario: "postulaciones", lugar: "Oficinas Polanco" },
  { id: 15, titulo: "Junta con el equipo de campo", inicio: a(-1, 9), fin: a(-1, 10), calendario: "trabajo", lugar: "" },
];
