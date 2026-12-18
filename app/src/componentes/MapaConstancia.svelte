<script lang="ts">
  import { mapa } from "../lib/rutina";
  import { corta } from "../lib/texto";
  import type { Habito } from "../lib/tipos";

  /** Cuadrícula de 12 semanas: columnas = semanas, filas = días (domingo arriba). */
  let { habito, semanas = 12 }: { habito: Habito; semanas?: number } = $props();
  const celdas = $derived(mapa(habito, semanas));
</script>

<div class="mapa" style:--n={semanas} role="img" aria-label="Constancia de {habito.nombre} en las últimas {semanas} semanas">
  {#each celdas as semana, s (s)}
    {#each semana as c (c.dia)}
      <span
        class="celda"
        class:toca={c.toca}
        class:hecho={c.hecho}
        class:futuro={c.futuro}
        title="{corta(c.dia + 'T12:00:00')}: {c.futuro ? 'por venir' : c.hecho ? 'hecho' : c.toca ? 'no se hizo' : 'no tocaba'}"
      ></span>
    {/each}
  {/each}
</div>

<style>
  .mapa {
    display: grid;
    grid-template-rows: repeat(7, 1fr);
    grid-template-columns: repeat(var(--n), 1fr);
    grid-auto-flow: column;
    gap: 3px;
    width: 100%;
    max-width: calc(var(--n) * 15px);
  }
  .celda {
    aspect-ratio: 1;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.03);
  }
  .celda.toca {
    background: rgba(255, 255, 255, 0.09);
  }
  .celda.hecho {
    background: rgba(238, 127, 69, 0.78);
  }
  .celda.futuro {
    background: transparent;
    outline: 1px dashed rgba(255, 255, 255, 0.07);
    outline-offset: -1px;
  }
</style>
