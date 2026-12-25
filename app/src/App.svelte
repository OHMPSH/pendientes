<script lang="ts">
  import Riel from "./componentes/Riel.svelte";
  import BarraModulo from "./componentes/BarraModulo.svelte";
  import BarraVentana from "./componentes/BarraVentana.svelte";
  import Pestanas from "./componentes/Pestanas.svelte";
  import Hoy from "./pantallas/Hoy.svelte";
  import Correo from "./pantallas/Correo.svelte";
  import Pendientes from "./pantallas/Pendientes.svelte";
  import Postulaciones from "./pantallas/Postulaciones.svelte";
  import Deseos from "./pantallas/Deseos.svelte";
  import Rutina from "./pantallas/Rutina.svelte";
  import Presupuesto from "./pantallas/Presupuesto.svelte";
  import Calendario from "./pantallas/Calendario.svelte";
  import Ajustes from "./pantallas/Ajustes.svelte";
  import Aviso from "./componentes/Aviso.svelte";
  import Confirmar from "./componentes/Confirmar.svelte";
  import * as api from "./lib/api";
  import { modulo, type Modulo, type Vista } from "./lib/navegacion";
  import type { Cuenta } from "./lib/tipos";

  let actual = $state<Modulo>("hoy");
  // Vista abierta de cada módulo: al volver a un módulo se queda donde estaba.
  let vistas: Record<string, string> = $state({
    correo: "importante",
    pendientes: "hoy",
    postulaciones: "resumen",
    deseos: "todos",
    rutina: "hoy",
    presupuesto: "resumen",
    calendario: "todos",
  });
  let contadores: Record<string, number> = $state({});
  let deVistas: Record<string, number> = $state({});
  let cuentas: Cuenta[] = $state([]);

  const def = $derived(modulo(actual));
  // El correo agrega una vista por cuenta conectada.
  const listaVistas: Vista[] = $derived(
    actual === "correo"
      ? [...def.vistas, ...cuentas.map((c) => ({ id: `cuenta-${c.id}`, nombre: c.nombre, color: c.color, grupo: "Cuentas" }))]
      : // «Ofertas» solo existe en el modo «Tengo trabajo».
        def.vistas.filter((v) => v.id !== "ofertas" || "ofertas" in contadores),
  );

  // Sin config.toml o sin base no se piden datos: Hoy explica qué falta.
  let listo = $state(false);
  let prueba = $state(false);
  api.estadoApp().then((e) => ({ listo, prueba } = e));

  async function actualizar() {
    if (!listo) return;
    contadores = await api.contadores();
    if (!("ofertas" in contadores) && vistas.postulaciones === "ofertas") vistas.postulaciones = "resumen";
    deVistas = await api.contadoresVista(actual);
  }
  // Al cambiar de módulo se recalculan sus contadores.
  $effect(() => {
    actual;
    if (listo) actualizar();
  });
  $effect(() => {
    if (listo) api.ajustes().then((a) => (cuentas = a.cuentas));
  });

  // Cambia para volver a leer la pantalla aunque ya estuviera abierta (un día nuevo).
  let vuelta = $state(0);

  // Correo que se pulsó en Hoy, para abrir ese y no el primero de la lista.
  let correoInicial: number | null = $state(null);

  function ir(m: Modulo, vista?: string, correo: number | null = null) {
    actual = m;
    correoInicial = correo;
    if (vista) vistas[m] = vista;
  }

  // La apertura programada pide ir a Hoy aunque la ventana ya estuviera abierta.
  if (api.enTauri) {
    import("@tauri-apps/api/event").then(({ listen }) => listen<string>("ir-a", (e) => {
        ir(e.payload as Modulo);
        vuelta += 1;
      }));
  }
</script>

<div class="marco">
  <Riel {actual} {contadores} ir={(m) => ir(m)} />
  {#if listaVistas.length}
    <BarraModulo {def} vistas={listaVistas} actual={vistas[actual]} contadores={deVistas} elegir={(v) => (vistas[actual] = v)} />
  {/if}
  <main>
    <BarraVentana {prueba} />
    {#if listaVistas.length}
      <Pestanas vistas={listaVistas} actual={vistas[actual]} elegir={(v) => (vistas[actual] = v)} />
    {/if}
    {#key `${actual}-${vuelta}`}
      <div class="entrada">
        {#if actual === "hoy"}
          <Hoy {ir} alCambiar={actualizar} />
        {:else if actual === "correo"}
          <Correo vista={vistas.correo} {cuentas} inicial={correoInicial} alCambiar={actualizar} />
        {:else if actual === "pendientes"}
          <Pendientes vista={vistas.pendientes} alCambiar={actualizar} />
        {:else if actual === "postulaciones"}
          <Postulaciones vista={vistas.postulaciones} ir={(v) => (vistas.postulaciones = v)} alCambiar={actualizar} />
        {:else if actual === "deseos"}
          <Deseos vista={vistas.deseos} alCambiar={actualizar} />
        {:else if actual === "rutina"}
          <Rutina vista={vistas.rutina} alCambiar={actualizar} />
        {:else if actual === "presupuesto"}
          <Presupuesto vista={vistas.presupuesto} ir={(v) => (vistas.presupuesto = v)} />
        {:else if actual === "calendario"}
          <Calendario vista={vistas.calendario} {ir} />
        {:else}
          <Ajustes alCambiar={actualizar} />
        {/if}
      </div>
    {/key}
  </main>
</div>
<Aviso />
<Confirmar />

<style>
  .marco {
    display: flex;
    height: 100%;
  }
  main {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  .entrada {
    flex: 1;
    min-height: 0;
    overflow: auto;
    animation: entrar var(--medio) var(--curva);
  }
  @keyframes entrar {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
