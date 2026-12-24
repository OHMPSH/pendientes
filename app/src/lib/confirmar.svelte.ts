// Ventana de confirmación única de la app. Se usa así:
//   if (await confirmar({ titulo: "¿Eliminar deseo?", texto: "…", boton: "Eliminar" })) …

export interface Pregunta {
  /** Verbo y sustantivo: «¿Eliminar pendiente?». */
  titulo: string;
  /** Consecuencia concreta. */
  texto: string;
  /** Repite el verbo del título. */
  boton: string;
}

export const dialogo: { pregunta: Pregunta | null } = $state({ pregunta: null });

let responder: ((si: boolean) => void) | undefined;

export function confirmar(p: Pregunta): Promise<boolean> {
  responder?.(false);
  dialogo.pregunta = p;
  return new Promise((r) => (responder = r));
}

export function contestar(si: boolean) {
  dialogo.pregunta = null;
  responder?.(si);
  responder = undefined;
}
