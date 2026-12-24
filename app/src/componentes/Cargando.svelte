<script lang="ts">
  import type { Snippet } from "svelte";
  import Boton from "./Boton.svelte";
  import type { Carga } from "../lib/carga.svelte";

  /** Mientras llegan los datos muestra siluetas del tamaño del contenido; si fallan,
   *  lo dice y ofrece reintentar. Así «no hay nada» solo aparece cuando es verdad. */
  let {
    carga,
    filas = 4,
    alto = 60,
    columnas = "1fr",
    children,
  }: { carga: Carga; filas?: number; alto?: number; columnas?: string; children: Snippet } = $props();
</script>

{#if carga.estado === "lista"}
  {@render children()}
{:else if carga.estado === "error"}
  <div class="fallo" role="alert">
    <p>No se pudo cargar.</p>
    <Boton icono="recargar" onclick={carga.leer}>Reintentar</Boton>
  </div>
{:else}
  <div class="siluetas" role="status" aria-label="Cargando" style:grid-template-columns={columnas}>
    {#each { length: filas }, i (i)}<span style:height="{alto}px"></span>{/each}
  </div>
{/if}

<style>
  .fallo {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--esp-3);
    padding: var(--esp-3) 0;
    color: var(--texto-2);
  }
  /* Tardan un instante en aparecer: si los datos llegan enseguida no hay parpadeo. */
  .siluetas {
    display: grid;
    gap: var(--esp-2);
    animation: aparecer 0ms 150ms backwards;
  }
  .siluetas span {
    border-radius: var(--radio-control);
    background: var(--superficie-2);
    animation: latir 1.4s ease-in-out infinite alternate;
  }
  @keyframes aparecer {
    from {
      opacity: 0;
    }
  }
  @keyframes latir {
    to {
      opacity: 0.45;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .siluetas span {
      animation: none;
    }
  }
</style>
