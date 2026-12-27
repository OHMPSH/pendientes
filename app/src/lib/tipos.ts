// Tipos compartidos por la interfaz y la capa de datos.

export const ESTADOS = [
  "Postulado (antes)",
  "Postulado",
  "Solicitado",
  "CV Visto",
  "En proceso",
  "Test pendiente",
  "Finalista",
  "Finalizado",
  "Rechazado",
] as const;
export type Estado = (typeof ESTADOS)[number];

export const PLATAFORMAS = ["Computrabajo", "OCC", "LinkedIn", "Otra"] as const;
export type Plataforma = (typeof PLATAFORMAS)[number];

export interface Vacante {
  id: number;
  fila: number;
  puesto: string;
  empresa: string;
  plataforma: Plataforma;
  lugar: string;
  sueldo: string;
  modalidad: string;
  requisitos: string;
  estado: Estado;
  activa: boolean;
  notas: string;
  /** Fecha ISO del último cambio. */
  actualizado: string;
}

/** A dónde ir desde el detalle de una postulación. */
export interface Accesos {
  /** El último que llegó de esa postulación. */
  correo: { id: number; asunto: string; fecha: string } | null;
  /** Se conoce la página de postulaciones de su plataforma. */
  pagina: boolean;
}

/** plazo: nadie contestó en los días elegidos en Ajustes. */
export type Origen = "correo" | "manual" | "excel" | "plazo";

export interface Cambio {
  fecha: string;
  anterior: Estado | null;
  nuevo: Estado;
  origen: Origen;
  /** Asunto del correo o descripción del cambio. */
  detalle: string;
}

export type Prioridad = 1 | 2 | 3;

export interface Pendiente {
  id: number;
  titulo: string;
  detalle: string;
  /** Fecha ISO (solo día) o null. */
  limite: string | null;
  prioridad: Prioridad;
  hecho: boolean;
  lista: Lista;
  origen: OrigenPendiente;
  /** Correo del que salió, si vino de uno. */
  correo?: number | null;
}

export type PendienteNuevo = Omit<Pendiente, "id" | "hecho" | "origen" | "correo">;

export interface Sugerencia {
  fila: number;
  puesto: string;
  empresa: string;
  estado: Estado;
  activa: boolean;
}

export interface Revision {
  id: number;
  fecha: string;
  remitente: string;
  asunto: string;
  /** Estado que aplicaría el correo (null si solo informa). */
  estado: Estado | null;
  /** revisar = varias vacantes posibles; sin_coincidencia = ninguna en el Excel. */
  motivo: "revisar" | "sin_coincidencia";
  sugerencias: Sugerencia[];
}

export interface CambioReciente {
  vacante: string;
  empresa: string;
  anterior: Estado | null;
  nuevo: Estado;
  fecha: string;
}

export interface Resumen {
  nombre: string;
  /** Vacantes activas por estado. */
  porEstado: Partial<Record<Estado, number>>;
  activas: number;
  cerradas: number;
  evaluaciones: Pendiente[];
  vencidos: Pendiente[];
  recientes: CambioReciente[];
  porRevisar: number;
  /** «Tengo trabajo»: las vacantes que llegan son solo las que pagan más. */
  conTrabajo: boolean;
  ultimaRevision: string;
}

/** Modo de Postulaciones. Montos en centavos al mes. */
export interface ModoTrabajo {
  conTrabajo: boolean;
  /** null: se usa el salario del Presupuesto. */
  sueldoMinimo: number | null;
  /** Salario del Presupuesto; 0 si no se ha escrito. */
  sueldoActual: number;
  /** Días sin correos para darla por rechazada; 0 = nunca. */
  diasSinRespuesta: number;
  /** Cuántas ya pasaron ese plazo y se cerrarán en la próxima revisión. */
  porVencer: number;
}

export interface Ajustes {
  horaResumen: string;
  /** Horas del resumen automático, de 07:00 a 23:00; vacío si está apagado. */
  horasResumen: string[];
  cuentas: Cuenta[];
  rutaExcel: string;
  ntfyTema: string | null;
  arranqueWindows: boolean;
}

/** Si la app pudo abrir config.toml y la base; si no, el motivo. */
export interface EstadoApp {
  listo: boolean;
  error: string | null;
  /** App de prueba, con datos copiados. */
  prueba: boolean;
}

/** Conexión con la Raspberry, donde trabaja el motor. */
export interface EstadoRaspberry {
  configurada: boolean;
  /** La laptop trabaja sola porque no la encontró. */
  sola: boolean;
  automatico: boolean;
  /** Cambios hechos sin conexión que no se pudieron juntar. */
  sinJuntar: string[];
}

/** Un dispositivo vinculado para ver Pendientes fuera de casa. */
export interface Telefono {
  id: number;
  nombre: string;
  /** «vinculado el … · entró el …» */
  detalle: string;
}

/** Una muestra de la Raspberry, cada 5 minutos. */
export interface Muestra {
  hora: string;
  temperatura: number;
  procesador: number | null;
  /** MB */
  memoria: number;
  ventilador: number | null;
  encendidaHoras: number;
  /** MB */
  discoLibre: number;
  avisos: string;
  teleAbierta: boolean;
  fallas: number;
}

/** Lo que la Raspberry registra de sí misma y su último reporte. */
export interface Monitoreo {
  ahora: string;
  muestras: Muestra[];
  eventos: { hora: string; texto: string }[];
  /** Última revisión de sus servicios. */
  revisado: string | null;
  reporte: string | null;
}

/** Un servicio de la Raspberry que falló; `hasta` vacío si sigue. */
export interface Falla {
  id: string;
  nombre: string;
  detalle: string;
  desde: string;
  hasta: string | null;
}

export interface ResultadoAsignar {
  estado: Estado | null;
  escritoEnExcel: boolean;
  enEspera: boolean;
}

// ---- Centro personal: correo, deseos, rutina y calendario ----

export type Lista = "Personal" | "Casa" | "Trabajo";
export const LISTAS: Lista[] = ["Personal", "Casa", "Trabajo"];
export type OrigenPendiente = "manual" | "correo" | "postulacion";

export interface Cuenta {
  id: number;
  nombre: string;
  correo: string;
  color: string;
  /** Hay sesión guardada; si no, hay que conectarla de nuevo. */
  sesion: boolean;
  /** La cuenta de postulaciones y Excel; no se quita desde la app. */
  trabajo: boolean;
  /** Lugar entre las sesiones de Google del navegador (0 = la primera); null: preguntar. */
  posicion: number | null;
}

/** «sin_clasificar»: ninguna regla lo reconoció; solo se ve en el resumen. */
export type Categoria = "pago" | "paquete" | "cita" | "seguridad" | "postulacion" | "sin_clasificar";

export interface DatoCorreo {
  etiqueta: string;
  valor: string;
}

export interface Correo {
  id: number;
  cuenta: number;
  categoria: Categoria;
  remitente: string;
  asunto: string;
  fecha: string;
  extracto: string;
  /** Lo que las reglas sacaron del correo: monto, fecha límite, estado del envío. */
  datos: DatoCorreo[];
  /** Fecha límite (solo día), si el correo trae una. */
  limite: string | null;
  importante: boolean;
  leido: boolean;
  atendido: boolean;
  /** Ya se convirtió en un pendiente. */
  conPendiente: boolean;
}

export type TipoDeseo = "comprar" | "viaje" | "aprender" | "meta";

export interface Deseo {
  id: number;
  nombre: string;
  tipo: TipoDeseo;
  precio: number | null;
  enlace: string;
  prioridad: Prioridad;
  nota: string;
  cumplido: boolean;
  /** Índice de la paleta de portada. */
  portada: number;
}

export type DeseoNuevo = Omit<Deseo, "id" | "cumplido" | "portada">;

export interface Habito {
  id: number;
  nombre: string;
  /** Días de la semana en que toca (0 = domingo). */
  dias: number[];
  hora: string | null;
  color: string;
  /** Días cumplidos (fechas AAAA-MM-DD). */
  hechos: string[];
}

export type HabitoNuevo = Omit<Habito, "id" | "hechos">;

export interface PuntoResumen {
  tipo: "pago" | "pendiente" | "cita" | "correo" | "postulacion";
  texto: string;
  /** Correos de donde salió; al abrirlos todos, el punto se quita. */
  correos: number[];
  /** Pendiente del que habla; al marcarlo como hecho, el punto se quita. */
  pendiente?: number | null;
  /** Correo del que salió ese pendiente. */
  correo?: number | null;
  /** Día de la cita o del pago. */
  dia?: string | null;
  urgente?: boolean;
}

export interface ResumenDia {
  frase: string;
  /** Lo que llegó, contado en texto, un párrafo por tema. */
  explicacion: { texto: string; correos: number[]; importante?: boolean }[];
  puntos: PuntoResumen[];
  /** Cuándo se hizo. */
  hecho: string;
  conClaude: boolean;
  /** Por qué no lo redactó Claude, si estaba conectado. */
  nota: string | null;
}

export type EstadoClaude = "conectado" | "desconectado" | "no_instalado";

export type Calendario = "personal" | "trabajo" | "postulaciones";

export interface Evento {
  id: number;
  titulo: string;
  inicio: string;
  fin: string;
  todoElDia: boolean;
  calendario: Calendario;
  lugar: string;
  /** Página en Google Calendar, o vacío. */
  enlace: string;
}

/** Un calendario de una cuenta conectada. */
export interface CalendarioCuenta {
  id: number;
  nombre: string;
  cuenta: string;
  grupo: Calendario;
  visible: boolean;
}
