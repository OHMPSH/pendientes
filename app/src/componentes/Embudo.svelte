<script lang="ts">
  // Lo memorable de Inicio: las postulaciones activas avanzando por etapas.
  import { colorEstado, ETAPAS } from "../lib/estados";
  import type { Estado } from "../lib/tipos";

  let {
    porEstado,
    cerradas,
    alElegir,
  }: { porEstado: Partial<Record<Estado, number>>; cerradas: number; alElegir: () => void } = $props();

  const etapas = $derived(
    ETAPAS.map((e) => ({
      ...e,
      total: e.estados.reduce((s, x) => s + (porEstado[x] ?? 0), 0),
      color: colorEstado(e.estados[0]),
    })),
  );
  const maximo = $derived(Math.max(1, ...etapas.map((e) => e.total)));
</script>

<section aria-label="Postulaciones activas por etapa">
  <ol>
    {#each etapas as e (e.nombre)}
      <li style:--c={e.color}>
        <button onclick={alElegir} title="Ver postulaciones">
          <span class="numero">{e.total}</span>
          <span class="nombre">{e.nombre}</span>
          <span class="barra" style:--p={e.total / maximo}></span>
        </button>
      </li>
    {/each}
  </ol>
  <p class="cerradas"><strong>{cerradas}</strong> cerradas</p>
</section>

<style>
  section {
    display: flex;
    align-items: stretch;
    gap: var(--esp-4);
    padding: var(--esp-5);
    border-radius: var(--radio-panel);
    background: var(--superficie);
    box-shadow: var(--sombra);
  }
  ol {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    flex: 1;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: relative;
  }
  /* Flecha entre etapas: el orden importa, es un avance. */
  li + li::before {
    content: "";
    position: absolute;
    left: 2px;
    top: 24px;
    width: 8px;
    height: 8px;
    border-top: 1.5px solid var(--texto-3);
    border-right: 1.5px solid var(--texto-3);
    transform: rotate(45deg);
    opacity: 0.6;
  }
  button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: var(--esp-1) var(--esp-4);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    text-align: left;
  }
  li + li button {
    padding-left: var(--esp-5);
  }
  button:hover .numero {
    transform: translateY(-1px);
  }
  .numero {
    font-family: var(--letra-display);
    font-size: 40px;
    font-weight: 600;
    line-height: 1.05;
    color: var(--c);
    font-variant-numeric: tabular-nums;
    transition: transform var(--rapido) var(--curva);
  }
  .nombre {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .barra {
    height: 4px;
    margin-top: var(--esp-3);
    border-radius: 2px;
    background: linear-gradient(
      to right,
      var(--c) calc(var(--p) * 100%),
      color-mix(in srgb, var(--c) 16%, transparent) 0
    );
  }
  .cerradas {
    align-self: center;
    padding-left: var(--esp-5);
    border-left: 1px solid var(--borde);
    color: var(--texto-3);
    font-size: var(--t-s);
    white-space: nowrap;
  }
  .cerradas strong {
    display: block;
    color: var(--texto-2);
    font-size: var(--t-xl);
  }
  @media (max-width: 1100px) {
    .numero {
      font-size: 32px;
    }
    button {
      padding-inline: var(--esp-2);
    }
  }
</style>
