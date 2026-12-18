<script lang="ts">
  import { diasHasta, corta } from "../lib/texto";
  import type { Pendiente, Prioridad } from "../lib/tipos";

  let { p, guardar }: { p: Pendiente; guardar: (p: Pendiente) => void } = $props();

  const PRIORIDAD: Record<Prioridad, string> = { 1: "Baja", 2: "Media", 3: "Alta" };
  const vence = $derived.by(() => {
    if (!p.limite) return { texto: "Sin fecha", tarde: false };
    const d = diasHasta(p.limite);
    if (d < 0) return { texto: `Venció ${corta(p.limite + "T12:00:00")}`, tarde: !p.hecho };
    if (d === 0) return { texto: "Hoy", tarde: !p.hecho };
    if (d === 1) return { texto: "Mañana", tarde: false };
    return { texto: corta(p.limite + "T12:00:00"), tarde: false };
  });
</script>

<li class:hecho={p.hecho}>
  <button
    class="marca"
    class:alta={p.prioridad === 3}
    role="checkbox"
    aria-checked={p.hecho}
    aria-label={p.hecho ? `Marcar «${p.titulo}» como pendiente` : `Marcar «${p.titulo}» como hecho`}
    onclick={() => guardar({ ...p, hecho: !p.hecho })}
  >
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.5 2.5L12 5.5" /></svg>
  </button>
  <div class="cuerpo">
    <span class="titulo">{p.titulo}</span>
    {#if p.detalle}<span class="detalle">{p.detalle}</span>{/if}
  </div>
  <label class="fecha" class:tarde={vence.tarde}>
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
</li>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 56px;
    padding: var(--esp-2) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  .marca {
    display: grid;
    place-items: center;
    flex: none;
    width: 22px;
    height: 22px;
    padding: 0;
    border: 1.5px solid var(--texto-3);
    border-radius: 50%;
    background: none;
    transition:
      background var(--medio) var(--curva),
      border-color var(--medio) var(--curva);
  }
  .marca.alta {
    border-color: var(--estado-test);
  }
  .marca svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: #fff;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 12;
    stroke-dashoffset: 12;
    transition: stroke-dashoffset var(--medio) var(--curva);
  }
  .hecho .marca {
    border-color: var(--acento);
    background: var(--acento);
  }
  .hecho .marca svg {
    stroke-dashoffset: 0;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .titulo {
    transition: color var(--medio) var(--curva);
  }
  .hecho .titulo {
    color: var(--texto-3);
    text-decoration: line-through;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fecha {
    position: relative;
    flex: none;
    min-width: 96px;
    color: var(--texto-2);
    font-size: var(--t-s);
    text-align: right;
  }
  .fecha.tarde {
    color: var(--peligro);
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
