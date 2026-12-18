<script lang="ts">
  import Icono from "./Icono.svelte";
  import IconoModulo from "./IconoModulo.svelte";
  import type { DefModulo, Vista } from "../lib/navegacion";

  let {
    def,
    vistas,
    actual,
    contadores,
    elegir,
  }: {
    def: DefModulo;
    vistas: Vista[];
    actual: string;
    contadores: Record<string, number>;
    elegir: (id: string) => void;
  } = $props();

  /** Vistas agrupadas: primero las sin grupo, luego cada grupo con su título. */
  const grupos = $derived.by(() => {
    const mapa = new Map<string, Vista[]>();
    for (const v of vistas) {
      const g = v.grupo ?? "";
      mapa.set(g, [...(mapa.get(g) ?? []), v]);
    }
    return [...mapa.entries()];
  });
</script>

<aside aria-label="Vistas de {def.nombre}">
  <header>
    <IconoModulo icono={def.icono} color={def.color} tam={34} />
    <h2>{def.nombre}</h2>
  </header>
  {#each grupos as [grupo, lista] (grupo)}
    {#if grupo}<h3>{grupo}</h3>{/if}
    <ul>
      {#each lista as v (v.id)}
        {@const n = contadores[v.id] ?? 0}
        <li>
          <button class:activa={actual === v.id} aria-current={actual === v.id ? "page" : undefined} onclick={() => elegir(v.id)}>
            {#if v.color}
              <span class="punto" style:background={v.color}></span>
            {:else if v.icono}
              <Icono nombre={v.icono} tam={18} />
            {/if}
            <span class="nombre">{v.nombre}</span>
            {#if n}<span class="cuenta">{n}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/each}
</aside>

<style>
  aside {
    flex: none;
    width: var(--barra-ancho);
    padding: var(--esp-5) var(--esp-3);
    overflow-y: auto;
    background: rgba(12, 14, 28, 0.42);
    border-right: 1px solid var(--borde);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    padding: 0 var(--esp-2) var(--esp-4);
  }
  h2 {
    font-family: var(--letra-display);
    font-size: var(--t-xl);
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  h3 {
    margin: var(--esp-4) var(--esp-3) var(--esp-1);
    color: var(--texto-3);
    font-size: var(--t-xs);
    font-weight: 600;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    width: 100%;
    height: 38px;
    padding: 0 var(--esp-3);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    color: var(--texto-2);
    text-align: left;
    transition:
      background var(--rapido) var(--curva),
      color var(--rapido) var(--curva);
  }
  button:hover {
    background: var(--superficie);
    color: var(--texto);
  }
  button.activa {
    background: var(--superficie-2);
    color: var(--texto);
    font-weight: 600;
    box-shadow: 0 1px 0 rgba(255, 255, 255, 0.06) inset;
  }
  .punto {
    flex: none;
    width: 10px;
    height: 10px;
    margin: 0 4px;
    border-radius: 50%;
    box-shadow: 0 0 10px currentColor;
  }
  .nombre {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cuenta {
    color: var(--texto-3);
    font-size: var(--t-s);
    font-variant-numeric: tabular-nums;
  }
  .activa .cuenta {
    color: var(--texto-2);
  }
  @media (max-width: 1000px) {
    aside {
      display: none;
    }
  }
</style>
