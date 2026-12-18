// Último error de un comando, para mostrarlo en la franja de aviso de la app.

export const error = $state({ texto: "" });

let temporizador: ReturnType<typeof setTimeout> | undefined;

/** Muestra el mensaje de un error durante 8 segundos. */
export function mostrarError(e: unknown) {
  error.texto = e instanceof Error ? e.message : String(e);
  clearTimeout(temporizador);
  temporizador = setTimeout(() => (error.texto = ""), 8000);
}

export function cerrarError() {
  clearTimeout(temporizador);
  error.texto = "";
}
