<script lang="ts">
  import BarraLateral from "./componentes/BarraLateral.svelte";
  import Inicio from "./pantallas/Inicio.svelte";
  import Postulaciones from "./pantallas/Postulaciones.svelte";
  import Pendientes from "./pantallas/Pendientes.svelte";
  import PorRevisar from "./pantallas/PorRevisar.svelte";
  import Ajustes from "./pantallas/Ajustes.svelte";
  import * as api from "./lib/api";
  import type { Pantalla } from "./lib/navegacion";

  type Tema = "oscuro" | "claro";
  let pantalla: Pantalla = $state("inicio");
  let tema: Tema = $state((localStorage.getItem("tema") as Tema) ?? "oscuro");
  let porRevisar = $state(0);

  $effect(() => {
    document.documentElement.dataset.tema = tema;
    localStorage.setItem("tema", tema);
  });

  /** Recalcula el contador de la barra (tras asignar o descartar). */
  async function actualizarContador() {
    porRevisar = (await api.porRevisar()).length;
  }
  actualizarContador();
</script>

<div class="marco">
  <BarraLateral
    actual={pantalla}
    {porRevisar}
    {tema}
    ir={(p) => (pantalla = p)}
    cambiarTema={() => (tema = tema === "oscuro" ? "claro" : "oscuro")}
  />
  <main>
    {#if pantalla === "inicio"}
      <Inicio ir={(p) => (pantalla = p)} />
    {:else if pantalla === "postulaciones"}
      <Postulaciones />
    {:else if pantalla === "pendientes"}
      <Pendientes />
    {:else if pantalla === "revisar"}
      <PorRevisar alCambiar={actualizarContador} />
    {:else}
      <Ajustes />
    {/if}
  </main>
</div>

<style>
  .marco {
    display: flex;
    height: 100%;
  }
  main {
    flex: 1;
    min-width: 0;
    overflow: auto;
  }
</style>
