// Datos de ejemplo para revisar el diseño sin tocar datos reales.
// Empresas, puestos y correos inventados; se generan siempre iguales (semilla fija).

import type {
  Ajustes,
  Cambio,
  CorreoOferta,
  ModoTrabajo,
  Estado,
  Pendiente,
  Plataforma,
  Revision,
  Vacante,
} from "./tipos";
import { diaLocal } from "./texto";

/** Generador pseudoaleatorio con semilla (mulberry32): mismos datos en cada carga. */
export function azar(semilla: number) {
  let s = semilla >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const r = azar(18122026);
const uno = <T,>(lista: readonly T[]): T => lista[Math.floor(r() * lista.length)];

const PUESTOS = [
  "Ingeniero de Soporte N1",
  "Técnico de Redes y Telecomunicaciones",
  "Analista NOC",
  "Ingeniero de Campo RF",
  "Técnico en Fibra Óptica",
  "Ingeniero de Implementación",
  "Soporte Técnico TI",
  "Ingeniero en Electrónica",
  "Técnico de Mantenimiento Electrónico",
  "Analista de Monitoreo",
  "Ingeniero de Pruebas",
  "Desarrollador de Firmware Jr",
  "Ingeniero de Servicio",
  "Técnico de Instalación CCTV",
  "Ingeniero de Proyectos de Telecomunicaciones",
  "Analista de Infraestructura",
  "Ingeniero de Automatización y Control",
  "Técnico de Laboratorio Electrónico",
  "Ingeniero de Radiofrecuencia Jr (drive test, optimización de red 4G/5G y reportes semanales)",
];
const EMPRESAS = [
  "Redes Altiplano",
  "Conecta Norte",
  "Grupo Vértice",
  "Telemática Andina",
  "Sistemas Lumen",
  "Importante empresa del sector",
  "Ondas del Valle",
  "Integra Soluciones",
  "Nodo Central",
  "Faro Ingeniería",
  "Circuito Abierto",
  "Kappa Servicios",
];
const LUGARES = ["Benito Juárez", "Miguel Hidalgo", "Iztapalapa", "Tlalnepantla", "Naucalpan", "Remoto"];
const SUELDOS = ["A convenir", "$14,000", "$16,500", "$18,000", "$21,000", "$25,000"];
const MODALIDADES = ["Presencial, L-V", "Híbrido", "Remoto", "Rol de turnos"];
const PLATAFORMAS: Plataforma[] = ["Computrabajo", "Computrabajo", "Computrabajo", "OCC", "LinkedIn", "LinkedIn", "Otra"];
// Peso de cada estado: muchas postuladas, pocas finalistas.
const ESTADOS_PESO: Estado[] = [
  ...Array<Estado>(30).fill("Postulado"),
  ...Array<Estado>(6).fill("Postulado (antes)"),
  ...Array<Estado>(10).fill("Solicitado"),
  ...Array<Estado>(18).fill("CV Visto"),
  ...Array<Estado>(6).fill("En proceso"),
  ...Array<Estado>(2).fill("Test pendiente"),
  ...Array<Estado>(1).fill("Finalista"),
  ...Array<Estado>(14).fill("Finalizado"),
  ...Array<Estado>(11).fill("Rechazado"),
];

export const HOY = new Date();
export function haceDias(dias: number, hora = 9): string {
  const d = new Date(HOY);
  d.setDate(d.getDate() - dias);
  d.setHours(hora, Math.floor(r() * 60), 0, 0);
  return d.toISOString();
}
export function enDias(dias: number): string {
  const d = new Date(HOY);
  d.setDate(d.getDate() + dias);
  return diaLocal(d);
}

export const vacantes: Vacante[] = Array.from({ length: 300 }, (_, i) => {
  const estado = uno(ESTADOS_PESO);
  const cerrada = estado === "Finalizado" || estado === "Rechazado";
  return {
    id: i + 1,
    fila: i + 2,
    puesto: uno(PUESTOS),
    empresa: uno(EMPRESAS),
    plataforma: uno(PLATAFORMAS),
    lugar: uno(LUGARES),
    sueldo: uno(SUELDOS),
    modalidad: uno(MODALIDADES),
    requisitos: "Ingeniería en Electrónica o Telecomunicaciones. Inglés intermedio. Manejo de herramientas de medición y redes.",
    estado,
    activa: !cerrada,
    notas: cerrada ? `[${Math.ceil(r() * 28)} nov] Computrabajo: proceso cerrado` : r() > 0.8 ? "Llamar después de las 4 pm." : "",
    actualizado: haceDias(Math.floor(r() * 90)),
  };
});

/** Historial inventado de una vacante, coherente con su estado actual. */
export function historialDe(v: Vacante): Cambio[] {
  const camino: Estado[] = ["Postulado", "CV Visto", "En proceso", "Test pendiente", "Finalista"];
  const fin = v.activa ? Math.max(camino.indexOf(v.estado), 0) : 2;
  const cambios: Cambio[] = [
    { fecha: haceDias(40), anterior: null, nuevo: "Postulado", origen: "excel", detalle: "Importada del Excel" },
  ];
  for (let i = 1; i <= fin; i++) {
    cambios.push({
      fecha: haceDias(40 - i * 8),
      anterior: camino[i - 1],
      nuevo: camino[i],
      origen: "correo",
      detalle: `${v.plataforma}: novedades en tu postulación a ${v.puesto}`,
    });
  }
  if (!v.activa) {
    cambios.push({
      fecha: haceDias(3),
      anterior: camino[fin],
      nuevo: v.estado,
      origen: "correo",
      detalle: `${v.plataforma}: el proceso con esta vacante terminó`,
    });
  }
  return cambios.reverse();
}

export const pendientes: Pendiente[] = [
  { id: 1, titulo: "Completar evaluación psicométrica", detalle: "Soporte Técnico TI — Grupo Vértice", limite: enDias(1), prioridad: 3, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 2, titulo: "Preparar entrevista técnica", detalle: "Analista NOC — Nodo Central", limite: enDias(2), prioridad: 3, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 3, titulo: "Enviar comprobante de estudios", detalle: "Ingeniero de Campo RF — Ondas del Valle", limite: enDias(-1), prioridad: 2, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 4, titulo: "Responder al reclutador por WhatsApp", detalle: "Técnico en Fibra Óptica — Conecta Norte", limite: enDias(-2), prioridad: 2, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 5, titulo: "Actualizar CV con el proyecto de antenas", detalle: "", limite: enDias(5), prioridad: 1, hecho: false, lista: "Trabajo", origen: "manual" },
  { id: 6, titulo: "Completar test de inglés", detalle: "Ingeniero de Implementación — Sistemas Lumen", limite: enDias(0), prioridad: 3, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 7, titulo: "Revisar vacantes nuevas de OCC", detalle: "", limite: null, prioridad: 1, hecho: false, lista: "Trabajo", origen: "manual" },
  { id: 8, titulo: "Confirmar horario de entrevista", detalle: "Ingeniero de Servicio — Faro Ingeniería", limite: enDias(3), prioridad: 2, hecho: false, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 9, titulo: "Pedir carta de recomendación", detalle: "", limite: enDias(10), prioridad: 1, hecho: false, lista: "Trabajo", origen: "manual" },
  { id: 10, titulo: "Subir constancia de situación fiscal", detalle: "Analista de Monitoreo — Kappa Servicios", limite: enDias(-4), prioridad: 1, hecho: true, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 11, titulo: "Video de presentación (2 min)", detalle: "Técnico de Redes — Telemática Andina", limite: enDias(-6), prioridad: 2, hecho: true, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 12, titulo: "Llenar solicitud en el portal de la empresa", detalle: "Ingeniero en Electrónica — Integra Soluciones", limite: enDias(-8), prioridad: 1, hecho: true, lista: "Trabajo", origen: "postulacion", correo: 1 },
  { id: 13, titulo: "Pagar recibo de luz", detalle: "Luz del Valle, $486.00", limite: enDias(4), prioridad: 2, hecho: false, lista: "Casa", origen: "correo", correo: 1 },
  { id: 14, titulo: "Recoger paquete en la sucursal", detalle: "Envíos Rápidos, guía 7H2K", limite: enDias(0), prioridad: 2, hecho: false, lista: "Casa", origen: "correo", correo: 1 },
  { id: 15, titulo: "Agendar servicio del coche", detalle: "", limite: null, prioridad: 1, hecho: false, lista: "Personal", origen: "manual" },
  { id: 16, titulo: "Comprar regalo para Ana", detalle: "Cumpleaños el 24", limite: enDias(5), prioridad: 2, hecho: false, lista: "Personal", origen: "manual" },
  { id: 17, titulo: "Renovar licencia de conducir", detalle: "", limite: enDias(12), prioridad: 2, hecho: false, lista: "Personal", origen: "manual" },
  { id: 18, titulo: "Ordenar el escritorio", detalle: "", limite: null, prioridad: 1, hecho: false, lista: "Casa", origen: "manual" },
  { id: 19, titulo: "Pagar tarjeta de crédito", detalle: "Banco Andino, pago mínimo $1,150.00", limite: enDias(2), prioridad: 3, hecho: false, lista: "Casa", origen: "correo", correo: 1 },
];

/** Sugerencias tomadas de vacantes activas con puesto parecido. */
function sugerenciasPara(puesto: string, n: number) {
  return vacantes
    .filter((v) => v.puesto === puesto)
    .slice(0, n)
    .map((v) => ({ fila: v.fila, puesto: v.puesto, empresa: v.empresa, estado: v.estado, activa: v.activa }));
}

const CORREOS: [string, string, Estado | null, "revisar" | "sin_coincidencia", number][] = [
  ["Computrabajo", "Alex, tienes novedades en tu postulación a Analista NOC", "Rechazado", "revisar", 3],
  ["Computrabajo", "Alex, hay una actualización en tu solicitud de empleo Soporte Técnico TI", "CV Visto", "revisar", 3],
  ["OCC", "Actualizamos el estado de tu postulación", "Finalizado", "revisar", 0],
  ["LinkedIn", "Conecta Norte ha visto tu solicitud", "CV Visto", "revisar", 2],
  ["Computrabajo", "Alex, tu candidatura avanza en el proceso de selección para Ingeniero de Pruebas", "Rechazado", "revisar", 2],
  ["OCC", "Actualizamos el estado de tu postulación", "Finalizado", "revisar", 0],
  ["Pandapé", "Inicia las evaluaciones para el puesto de Ingeniero de Implementación", "Test pendiente", "revisar", 3],
  ["Computrabajo", "Seguimiento de tu candidatura a la vacante Técnico de Instalación CCTV", "Postulado", "sin_coincidencia", 0],
  ["LinkedIn", "Alex, se ha enviado tu solicitud a Circuito Abierto", "Solicitado", "sin_coincidencia", 0],
  ["Indeed", "Postulación en Indeed: Técnico de Laboratorio", "Postulado", "sin_coincidencia", 1],
  ["Computrabajo", "Alex, tienes novedades en tu postulación a Ingeniero de Servicio", "CV Visto", "revisar", 3],
  ["OCC", "Actualización sobre tu postulación", null, "revisar", 0],
  ["LinkedIn", "Tu solicitud para el puesto de Analista de Infraestructura en Grupo Vértice", "Rechazado", "revisar", 2],
  ["Evaluarme", "Faro Ingeniería", "En proceso", "revisar", 1],
  ["Computrabajo", "Alex, hay una actualización en tu solicitud de empleo Técnico en Fibra Óptica", "CV Visto", "revisar", 3],
];

export const revisiones: Revision[] = CORREOS.map(([remitente, asunto, estado, motivo, n], i) => {
  const puesto = PUESTOS.find((p) => asunto.includes(p)) ?? uno(PUESTOS);
  return {
    id: 1000 + i,
    fecha: haceDias(Math.floor(i / 2), 8 + (i % 10)),
    remitente,
    asunto,
    estado,
    motivo,
    sugerencias: sugerenciasPara(puesto, n),
  };
});

export const modoTrabajo: ModoTrabajo = {
  conTrabajo: false,
  sueldoMinimo: null,
  empresas: "Telecom Ejemplo, Banco Ejemplo",
  sueldoActual: 1_800_000,
};

export const ofertas: CorreoOferta[] = [
  {
    id: 901,
    fecha: haceDias(0, 9),
    remitente: "Indeed <alertas@ejemplo.mx>",
    ofertas: [
      { puesto: "Ingeniero de redes", empresa: "Redes del Norte", sueldo: "$28,000 a $32,000 por mes", pagaMas: true },
      { puesto: "Analista NOC", empresa: "Telecom Ejemplo", sueldo: "", pagaMas: false },
    ],
  },
];

export const ajustes: Ajustes = {
  horaResumen: "07:30",
  cuentas: [
    { id: 1, nombre: "Trabajo", correo: "tu.trabajo@ejemplo.mx", color: "#b7a6d9", sesion: true, trabajo: true, posicion: 1 },
    { id: 2, nombre: "Personal", correo: "tu.personal@ejemplo.mx", color: "#c9a9b4", sesion: true, trabajo: false, posicion: null },
    { id: 3, nombre: "Compras", correo: "tus.compras@ejemplo.mx", color: "#9fb4c7", sesion: false, trabajo: false, posicion: null },
  ],
  rutaExcel: "C:\\Users\\…\\AppData\\Local\\Pendientes\\Vacantes.xlsx",
  ntfyTema: "pendientes-••••••••",
  arranqueWindows: true,
};

export const ultimaRevision = haceDias(0, Math.max(HOY.getHours() - 1, 7));
