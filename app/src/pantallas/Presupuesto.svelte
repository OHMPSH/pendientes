<script lang="ts">
  import Cargando from "../componentes/Cargando.svelte";
  import Resumen from "./PresupuestoResumen.svelte";
  import Suscripciones from "./PresupuestoSuscripciones.svelte";
  import Deudas from "./PresupuestoDeudas.svelte";
  import Ahorro from "./PresupuestoAhorro.svelte";
  import Historial from "./PresupuestoHistorial.svelte";
  import * as api from "../lib/api";
  import { Carga } from "../lib/carga.svelte";
  import type { Hacer, Presupuesto } from "../lib/presupuesto";

  let { vista, ir }: { vista: string; ir: (v: string) => void } = $props();

  let p: Presupuesto | null = $state(null);
  const carga = new Carga(async () => {
    p = await api.presupuesto();
  });
  const hacer: Hacer = async (cambio) => {
    await cambio;
    await carga.leer();
  };
</script>

<div class="pagina">
  <Cargando {carga} filas={5} alto={96}>
    {#if p}
      {#if vista === "suscripciones"}
        <Suscripciones {p} {hacer} />
      {:else if vista === "deudas"}
        <Deudas {p} {hacer} />
      {:else if vista === "ahorro"}
        <Ahorro {p} {hacer} />
      {:else if vista === "historial"}
        <Historial {p} {hacer} />
      {:else}
        <Resumen {p} {hacer} {ir} />
      {/if}
    {/if}
  </Cargando>
</div>

<style>
  .pagina {
    max-width: 1040px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
  }
  .pagina :global(.vacio) {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
  }
</style>
