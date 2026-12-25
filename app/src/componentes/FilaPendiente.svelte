<script lang="ts">
  import Marca from "./Marca.svelte";
  import EditarPendiente from "./EditarPendiente.svelte";
  import MenuMas from "./MenuMas.svelte";
  import Icono from "./Icono.svelte";
  import * as api from "../lib/api";
  import { cuandoVence } from "../lib/texto";
  import { COLOR_LISTA } from "../lib/navegacion";
  import type { Pendiente, Prioridad } from "../lib/tipos";

  let {
    p,
    guardar,
    eliminar,
    destacado = false,
  }: { p: Pendiente; guardar: (p: Pendiente) => void; eliminar: (p: Pendiente) => void; destacado?: boolean } = $props();

  // El que se pulsó en el resumen queda a la vista.
  let fila: HTMLLIElement;
  $effect(() => {
    if (destacado) fila.scrollIntoView({ block: "center" });
  });

  let editando = $state(false);

  const PRIORIDAD: Record<Prioridad, string> = { 1: "Baja", 2: "Media", 3: "Alta" };
  const ORIGEN = { correo: "Desde correo", postulacion: "Postulación", manual: "" };
  const vence = $derived(p.limite ? cuandoVence(p.limite) : { texto: "Sin fecha", tarde: false });
</script>

<li bind:this={fila} class:hecho={p.hecho} class:destacado aria-current={destacado || undefined}>
  {#if editando}
    <EditarPendiente
      {p}
      guardar={(x) => {
        editando = false;
        guardar(x);
      }}
      cancelar={() => (editando = false)}
    />
  {:else}
  <Marca
    hecho={p.hecho}
    etiqueta={p.hecho ? `Marcar «${p.titulo}» como pendiente` : `Marcar «${p.titulo}» como hecho`}
    alCambiar={() => guardar({ ...p, hecho: !p.hecho })}
  />
  <div class="cuerpo">
    <span class="titulo">
      {#if p.prioridad === 3 && !p.hecho}<span class="alta" title="Prioridad alta"><Icono nombre="prioridad" tam={16} /></span>{/if}
      {p.titulo}
    </span>
    <span class="detalle">
      <span class="lista" style:--c={COLOR_LISTA[p.lista]}>{p.lista}</span>
      {#if p.correo}
        {@const correo = p.correo}
        <!-- El error ya se muestra en la franja de aviso. -->
        <button class="gmail" onclick={() => api.abrirCorreo(correo).catch(() => {})}><Icono nombre="abrir" tam={14} />Abrir en Gmail</button>
      {:else if ORIGEN[p.origen]}<span class="origen">{ORIGEN[p.origen]}</span>{/if}
      {#if p.detalle}<span class="texto">{p.detalle}</span>{/if}
    </span>
  </div>
  <label class="fecha" class:tarde={vence.tarde && !p.hecho} class:hoy={vence.texto === "Hoy" && !p.hecho}>
    <span class="oculto-visual">Fecha límite</span>
    <span aria-hidden="true">{vence.texto}</span>
    <input type="date" value={p.limite ?? ""} onchange={(e) => guardar({ ...p, limite: e.currentTarget.value || null })} />
  </label>
  <label class="prioridad">
    <span class="oculto-visual">Prioridad</span>
    <select value={p.prioridad} onchange={(e) => guardar({ ...p, prioridad: Number(e.currentTarget.value) as Prioridad })}>
      {#each [3, 2, 1] as n (n)}<option value={n}>{PRIORIDAD[n as Prioridad]}</option>{/each}
    </select>
  </label>
  <MenuMas de={p.titulo} editar={() => (editando = true)} eliminar={() => eliminar(p)} />
  {/if}
</li>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 60px;
    padding: var(--esp-2) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  .destacado {
    background: var(--superficie-2);
  }
  .destacado .texto {
    white-space: normal;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex: 1;
    min-width: 0;
  }
  .titulo {
    display: flex;
    align-items: center;
    gap: 4px;
    transition: color var(--medio) var(--curva);
  }
  .alta {
    display: inline-flex;
    color: var(--texto);
  }
  .alta :global(svg) {
    stroke-width: 3;
  }
  .hecho .titulo {
    color: var(--texto-3);
    text-decoration: line-through;
  }
  .detalle {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    min-width: 0;
    font-size: var(--t-xs);
  }
  .lista {
    flex: none;
    color: var(--c);
    font-weight: 600;
  }
  .origen {
    flex: none;
    padding: 0 6px;
    border-radius: var(--radio-chip);
    background: var(--superficie-2);
    color: var(--texto-2);
  }
  .gmail {
    display: inline-flex;
    align-items: center;
    flex: none;
    gap: 4px;
    min-height: 28px;
    padding: 0 var(--esp-2);
    border: 1px solid var(--borde-fuerte);
    border-radius: var(--radio-chip);
    background: none;
    color: var(--acento-claro);
    font-size: var(--t-s);
  }
  .gmail:hover {
    background: var(--acento-fondo);
    border-color: var(--acento-borde);
  }
  .texto {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--texto-2);
  }
  .fecha {
    position: relative;
    flex: none;
    min-width: 110px;
    color: var(--texto-2);
    font-size: var(--t-s);
    text-align: right;
  }
  .fecha.tarde {
    color: var(--peligro);
    font-weight: 600;
  }
  .fecha.hoy {
    color: var(--texto);
    font-weight: 600;
  }
  /* El selector de fecha nativo queda encima, invisible: clic en el texto lo abre. */
  .fecha input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }
  .fecha:focus-within {
    outline: 2px solid var(--foco);
    outline-offset: 2px;
    border-radius: 4px;
  }
  select {
    height: 30px;
    padding: 0 var(--esp-2);
    border: 1px solid transparent;
    border-radius: var(--radio-control);
    background: transparent;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  select:hover {
    border-color: var(--borde);
  }
</style>
