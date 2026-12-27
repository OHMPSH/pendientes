// Única puerta a los datos. Dentro de Tauri usa los comandos de la app (datos reales);
// en el navegador usa los datos de ejemplo. Cada implementación se carga aparte, así los
// datos de ejemplo no ocupan memoria en la app de escritorio.

import type * as Ejemplo from "./api-ejemplo";
import { mostrarError } from "./avisos.svelte";

type Api = typeof Ejemplo;

/** true dentro de la ventana de Tauri. */
export const enTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const impl: Promise<Api> = enTauri ? import("./api-tauri") : import("./api-ejemplo");

/** Envuelve una función de la implementación elegida, con su misma firma. Un error se
 *  muestra en la franja de aviso y se vuelve a lanzar para que la acción no siga. */
function de<K extends keyof Api>(nombre: K): Api[K] {
  return (async (...args: unknown[]) => {
    const api = await impl;
    try {
      return await (api[nombre] as (...a: unknown[]) => unknown)(...args);
    } catch (e) {
      mostrarError(e);
      throw e;
    }
  }) as Api[K];
}

export const estadoApp = de("estadoApp");
export const vacantes = de("vacantes");
export const historial = de("historial");
export const accesos = de("accesos");
export const abrirPlataforma = de("abrirPlataforma");
export const pendientes = de("pendientes");
export const guardarPendiente = de("guardarPendiente");
export const eliminarPendiente = de("eliminarPendiente");
export const porRevisar = de("porRevisar");
export const asignar = de("asignar");
export const descartar = de("descartar");
export const descartarTodos = de("descartarTodos");
export const recuperar = de("recuperar");
export const modoTrabajo = de("modoTrabajo");
export const guardarModoTrabajo = de("guardarModoTrabajo");
export const resumen = de("resumen");
export const ajustes = de("ajustes");
export const guardarAjustes = de("guardarAjustes");
export const revisarAhora = de("revisarAhora");
export const conectarCuenta = de("conectarCuenta");
export const quitarCuenta = de("quitarCuenta");
export const posicionGmail = de("posicionGmail");
export const abrirExcel = de("abrirExcel");
export const correos = de("correos");
export const correosConId = de("correosConId");
export const atenderCorreo = de("atenderCorreo");
export const leerCorreo = de("leerCorreo");
export const pendienteDeCorreo = de("pendienteDeCorreo");
export const deseos = de("deseos");
export const guardarDeseo = de("guardarDeseo");
export const eliminarDeseo = de("eliminarDeseo");
export const habitos = de("habitos");
export const marcarHabito = de("marcarHabito");
export const guardarHabito = de("guardarHabito");
export const eliminarHabito = de("eliminarHabito");
export const presupuesto = de("presupuesto");
export const guardarSalario = de("guardarSalario");
export const guardarApartado = de("guardarApartado");
export const eliminarApartado = de("eliminarApartado");
export const guardarSuscripcion = de("guardarSuscripcion");
export const eliminarSuscripcion = de("eliminarSuscripcion");
export const guardarDeuda = de("guardarDeuda");
export const eliminarDeuda = de("eliminarDeuda");
export const guardarMovimiento = de("guardarMovimiento");
export const eliminarMovimiento = de("eliminarMovimiento");
export const resumenDia = de("resumenDia");
export const actualizarResumen = de("actualizarResumen");
export const estadoClaude = de("estadoClaude");
export const conectarClaude = de("conectarClaude");
export const desconectarClaude = de("desconectarClaude");
export const estadoRaspberry = de("estadoRaspberry");
export const vincularTelefono = de("vincularTelefono");
export const telefonos = de("telefonos");
export const desvincularTelefono = de("desvincularTelefono");
export const guardarAutomatico = de("guardarAutomatico");
export const vistoSinJuntar = de("vistoSinJuntar");
export const ponerseAlDia = de("ponerseAlDia");
export const monitoreo = de("monitoreo");
export const fallasRaspberry = de("fallasRaspberry");
export const abrirDashboard = de("abrirDashboard");
export const vistoFallas = de("vistoFallas");
export const eventos = de("eventos");
export const abrirCorreo = de("abrirCorreo");
export const abrirEvento = de("abrirEvento");
export const calendarios = de("calendarios");
export const configurarCalendario = de("configurarCalendario");
export const contadores = de("contadores");
export const contadoresVista = de("contadoresVista");
