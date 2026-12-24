// Estado de una lectura de datos: cargando, lista o con error (y cómo reintentar).

export type EstadoCarga = "cargando" | "lista" | "error";

export class Carga {
  estado: EstadoCarga = $state("cargando");
  #leer: () => Promise<void>;

  constructor(leer: () => Promise<void>) {
    this.#leer = leer;
    this.leer();
  }

  /** Lee otra vez. Si ya había datos en pantalla, se quedan mientras llegan los nuevos. */
  leer = async () => {
    if (this.estado === "error") this.estado = "cargando";
    try {
      await this.#leer();
      this.estado = "lista";
    } catch {
      // El motivo ya se muestra en la franja de aviso.
      if (this.estado !== "lista") this.estado = "error";
    }
  };
}

/** Aumenta cuando «Deshacer» devuelve un correo a Por revisar, para volver a leer la lista. */
export const cambios = $state({ revisiones: 0 });
