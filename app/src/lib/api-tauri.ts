// Dentro de la app de escritorio: cada función llama al comando de Tauri del mismo
// nombre (en snake_case), que lee o escribe la base SQLite del motor.

import { invoke } from "@tauri-apps/api/core";
import type { Apartado, Cada, Deuda, Movimiento, Presupuesto, Suscripcion } from "./presupuesto";
import type {
  Ajustes,
  Calendario,
  CalendarioCuenta,
  Cambio,
  Correo,
  Deseo,
  DeseoNuevo,
  EstadoApp,
  EstadoClaude,
  EstadoRaspberry,
  Telefono,
  Falla,
  Monitoreo,
  Evento,
  Habito,
  HabitoNuevo,
  Accesos,
  ModoTrabajo,
  Pendiente,
  PendienteNuevo,
  ResultadoAsignar,
  Resumen,
  ResumenDia,
  Revision,
  Vacante,
} from "./tipos";

export const estadoApp = () => invoke<EstadoApp>("estado_app");
export const vacantes = () => invoke<Vacante[]>("vacantes");
export const accesos = (id: number) => invoke<Accesos>("accesos", { id });
export const abrirPlataforma = (id: number) => invoke<void>("abrir_plataforma", { id });
export const historial = (id: number) => invoke<Cambio[]>("historial", { id });
export const pendientes = () => invoke<Pendiente[]>("pendientes");
export const guardarPendiente = (p: PendienteNuevo | Pendiente) => invoke<Pendiente>("guardar_pendiente", { p });
export const eliminarPendiente = (id: number) => invoke<void>("eliminar_pendiente", { id });
export const porRevisar = () => invoke<Revision[]>("por_revisar");
export const asignar = (evento: number, fila: number) => invoke<ResultadoAsignar>("asignar", { evento, fila });
export const descartar = (evento: number) => invoke<void>("descartar", { evento });
export const descartarTodos = (eventos: number[]) => invoke<number[]>("descartar_todos", { eventos });
export const recuperar = (evento: number, motivo: Revision["motivo"]) => invoke<void>("recuperar", { evento, motivo });
export const modoTrabajo = () => invoke<ModoTrabajo>("modo_trabajo");
export const guardarModoTrabajo = (m: ModoTrabajo) => invoke<void>("guardar_modo_trabajo", { m });
export const resumen = () => invoke<Resumen>("resumen");
export const ajustes = () => invoke<Ajustes>("ajustes");
export const guardarAjustes = (a: Ajustes) => invoke<void>("guardar_ajustes", { a });
export const revisarAhora = () => invoke<void>("revisar_ahora");
export const conectarCuenta = () => invoke<void>("conectar_cuenta");
export const quitarCuenta = (correo: string) => invoke<void>("quitar_cuenta", { correo });
export const posicionGmail = (correo: string, posicion: number | null) =>
  invoke<void>("posicion_gmail", { correo, posicion });
export const abrirExcel = () => invoke<void>("abrir_excel");
export const correos = () => invoke<Correo[]>("correos");
export const correosConId = (ids: number[]) => invoke<Correo[]>("correos_con_id", { ids });
export const atenderCorreo = (id: number, atendido = true) => invoke<void>("atender_correo", { id, atendido });
export const leerCorreo = (id: number) => invoke<void>("leer_correo", { id });
export const pendienteDeCorreo = (id: number) => invoke<Pendiente>("pendiente_de_correo", { id });
export const deseos = () => invoke<Deseo[]>("deseos");
export const guardarDeseo = (d: DeseoNuevo | Deseo) => invoke<Deseo>("guardar_deseo", { d });
export const eliminarDeseo = (id: number) => invoke<void>("eliminar_deseo", { id });
export const habitos = () => invoke<Habito[]>("habitos");
export const marcarHabito = (id: number, dia: string) => invoke<Habito>("marcar_habito", { id, dia });
export const guardarHabito = (h: HabitoNuevo | Habito) => invoke<Habito>("guardar_habito", { h });
export const eliminarHabito = (id: number) => invoke<void>("eliminar_habito", { id });
export const presupuesto = () => invoke<Presupuesto>("presupuesto");
export const guardarSalario = (salario: number, cada: Cada) => invoke<void>("guardar_salario", { salario, cada });
export const guardarApartado = (a: Apartado) => invoke<number>("guardar_apartado", { a });
export const eliminarApartado = (id: number) => invoke<void>("eliminar_apartado", { id });
export const guardarSuscripcion = (s: Suscripcion) => invoke<number>("guardar_suscripcion", { s });
export const eliminarSuscripcion = (id: number) => invoke<void>("eliminar_suscripcion", { id });
export const guardarDeuda = (d: Deuda) => invoke<number>("guardar_deuda", { d });
export const eliminarDeuda = (id: number) => invoke<void>("eliminar_deuda", { id });
export const guardarMovimiento = (m: Movimiento) => invoke<number>("guardar_movimiento", { m });
export const eliminarMovimiento = (id: number) => invoke<void>("eliminar_movimiento", { id });
export const resumenDia = () => invoke<ResumenDia | null>("resumen_dia");
export const actualizarResumen = () => invoke<ResumenDia>("actualizar_resumen");
export const estadoClaude = () => invoke<EstadoClaude>("estado_claude");
export const conectarClaude = () => invoke<void>("conectar_claude");
export const desconectarClaude = () => invoke<void>("desconectar_claude");
export const monitoreo = () => invoke<Monitoreo | null>("monitoreo");
export const fallasRaspberry = () => invoke<Falla[]>("fallas_raspberry");
export const abrirDashboard = () => invoke<void>("abrir_dashboard");
export const vistoFallas = () => invoke<void>("visto_fallas");
export const vincularTelefono = () => invoke<string>("vincular_telefono");
export const telefonos = () => invoke<Telefono[] | null>("telefonos");
export const desvincularTelefono = (id: number) => invoke<void>("desvincular_telefono", { id });
export const estadoRaspberry = () => invoke<EstadoRaspberry>("estado_raspberry");
export const guardarAutomatico = (activo: boolean) => invoke<void>("guardar_automatico", { activo });
export const vistoSinJuntar = () => invoke<void>("visto_sin_juntar");
export const ponerseAlDia = () => invoke<void>("ponerse_al_dia");
export const eventos = () => invoke<Evento[]>("eventos");
export const abrirCorreo = (id: number) => invoke<void>("abrir_correo", { id });
export const abrirEvento = (enlace: string) => invoke<void>("abrir_evento", { enlace });
export const calendarios = () => invoke<CalendarioCuenta[]>("calendarios");
export const configurarCalendario = (id: number, grupo: Calendario, visible: boolean) =>
  invoke<void>("configurar_calendario", { id, grupo, visible });
export const contadores = () => invoke<Record<string, number>>("contadores");
export const contadoresVista = (modulo: string) =>
  invoke<Record<string, number>>("contadores_vista", { modulo });
