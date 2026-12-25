<script lang="ts">
  // Tabla con desplazamiento virtual: solo dibuja las filas visibles.
  import ChipEstado from "./ChipEstado.svelte";
  import { corta } from "../lib/texto";
  import type { Vacante } from "../lib/tipos";

  let {
    filas,
    elegida,
    alElegir,
  }: { filas: Vacante[]; elegida: number | null; alElegir: (v: Vacante) => void } = $props();

  // Sin espacio para todas las columnas (p. ej. con el detalle abierto), cada fila usa dos
  // líneas: puesto arriba y empresa abajo, para que el puesto se lea completo.
  let ancho = $state(1000);
  const compacta = $derived(ancho < 760);
  const ALTO = $derived(compacta ? 60 : 44);
  const EXTRA = 8;
  let arriba = $state(0);
  let alto = $state(600);

  const desde = $derived(Math.max(0, Math.floor(arriba / ALTO) - EXTRA));
  const hasta = $derived(Math.min(filas.length, Math.ceil((arriba + alto) / ALTO) + EXTRA));
  const visibles = $derived(filas.slice(desde, hasta));
</script>

<div class="tabla" class:compacta bind:clientWidth={ancho} role="table" aria-label="Postulaciones" aria-rowcount={filas.length}>
  <div class="fila cabecera" role="row">
    <span role="columnheader">{compacta ? "Puesto y empresa" : "Puesto"}</span>
    {#if !compacta}
      <span role="columnheader">Empresa</span>
      <span role="columnheader">Sueldo</span>
      <span role="columnheader">Plataforma</span>
    {/if}
    <span role="columnheader">Estado</span>
    {#if !compacta}<span role="columnheader" class="fecha">Actualizado</span>{/if}
  </div>
  <div class="cuerpo" bind:clientHeight={alto} onscroll={(e) => (arriba = e.currentTarget.scrollTop)}>
    <div style:height="{filas.length * ALTO}px" style:position="relative">
      {#each visibles as v, i (v.id)}
        <button
          class="fila"
          class:cerrada={!v.activa}
          class:elegida={elegida === v.id}
          role="row"
          aria-rowindex={desde + i + 1}
          style:top="{(desde + i) * ALTO}px"
          style:height="{ALTO}px"
          onclick={() => alElegir(v)}
        >
          <span role="cell" title={v.puesto}>
            <span class="puesto">{v.puesto}</span>
            {#if compacta}<span class="empresa">{v.empresa}</span>{/if}
          </span>
          {#if !compacta}
            <span role="cell" title={v.empresa}>{v.empresa}</span>
            <span role="cell" title={v.sueldo}>{v.sueldo}</span>
            <span role="cell" class="plataforma">{v.plataforma}</span>
          {/if}
          <span role="cell"><ChipEstado estado={v.estado} /></span>
          {#if !compacta}<span role="cell" class="fecha">{corta(v.actualizado)}</span>{/if}
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .tabla {
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1;
    border: 1px solid var(--borde);
    border-radius: var(--radio-panel);
    background: var(--superficie);
    overflow: hidden;
  }
  .fila {
    display: grid;
    grid-template-columns: minmax(0, 2.4fr) minmax(0, 1.4fr) minmax(0, 1.1fr) 110px 150px 96px;
    align-items: center;
    gap: var(--esp-4);
    width: 100%;
    height: 44px;
    padding: 0 var(--esp-5);
    border: 0;
    border-bottom: 1px solid color-mix(in srgb, var(--borde) 60%, transparent);
    background: transparent;
    text-align: left;
  }
  .fila > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cabecera {
    flex: none;
    /* La barra de desplazamiento mide 10 px: sin esto las columnas no coinciden. */
    padding-right: calc(var(--esp-5) + 10px);
    color: var(--texto-3);
    font-size: var(--t-xs);
    font-weight: 600;
    background: var(--superficie-2);
    border-bottom: 1px solid var(--borde);
  }
  .cuerpo {
    flex: 1;
    overflow-y: scroll;
  }
  .cuerpo .fila {
    position: absolute;
    left: 0;
  }
  .cuerpo .fila:hover {
    background: color-mix(in srgb, var(--texto) 4%, transparent);
  }
  .fila.elegida {
    background: var(--acento-fondo);
  }
  .fila:focus-visible {
    outline-offset: -2px;
  }
  .puesto,
  .empresa {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .puesto {
    font-weight: 500;
  }
  .compacta .puesto,
  .compacta .empresa {
    display: block;
  }
  .empresa {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .compacta .fila {
    grid-template-columns: minmax(0, 1fr) 132px;
    gap: var(--esp-3);
    padding-left: var(--esp-4);
  }
  .plataforma,
  .fecha {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .fecha {
    text-align: right;
  }
  .cerrada .puesto {
    color: var(--texto-2);
  }
</style>
