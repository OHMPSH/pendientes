// Franja de aviso de la app: el último error de un comando o la confirmación de una acción
// que se puede deshacer.

export interface Accion {
  texto: string;
  hacer: () => void;
}

export const aviso: { texto: string; error: boolean; accion: Accion | null } = $state({
  texto: "",
  error: false,
  accion: null,
});

let temporizador: ReturnType<typeof setTimeout> | undefined;

function mostrar(texto: string, error: boolean, accion: Accion | null) {
  Object.assign(aviso, { texto, error, accion });
  reanudarAviso();
}

/** Muestra el mensaje de un error durante 8 segundos. */
export const mostrarError = (e: unknown) => mostrar(e instanceof Error ? e.message : String(e), true, null);

/** Confirma algo que acaba de pasar, con una acción opcional como «Deshacer». */
export const mostrarAviso = (texto: string, accion: Accion | null = null) => mostrar(texto, false, accion);

/** Con el cursor o el foco encima, el aviso no se va: da tiempo de leerlo y usarlo. */
export const pausarAviso = () => clearTimeout(temporizador);

export function reanudarAviso() {
  clearTimeout(temporizador);
  temporizador = setTimeout(cerrarAviso, 8000);
}

export function cerrarAviso() {
  clearTimeout(temporizador);
  Object.assign(aviso, { texto: "", accion: null });
}
