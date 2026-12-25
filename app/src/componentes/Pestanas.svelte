<script lang="ts">
  import type { Vista } from "../lib/navegacion";

  /** Vistas del módulo como pestañas; reemplaza la barra secundaria en ventanas angostas. */
  let { vistas, actual, elegir }: { vistas: Vista[]; actual: string; elegir: (id: string) => void } = $props();
</script>

<div class="pestanas" role="tablist">
  {#each vistas as v (v.id)}
    <button role="tab" aria-selected={actual === v.id} class:activa={actual === v.id} onclick={() => elegir(v.id)}>{v.nombre}</button>
  {/each}
</div>

<style>
  .pestanas {
    display: none;
    gap: var(--esp-1);
    padding: var(--esp-1) var(--esp-5) var(--esp-3);
    overflow-x: auto;
  }
  button {
    flex: none;
    height: 32px;
    padding: 0 var(--esp-3);
    border: 1px solid var(--borde);
    border-radius: var(--radio-chip);
    background: var(--superficie);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  button.activa {
    border-color: var(--acento-borde);
    background: var(--acento-fondo);
    color: var(--acento);
    font-weight: 600;
  }
  @media (max-width: 1000px) {
    .pestanas {
      display: flex;
    }
  }
</style>
