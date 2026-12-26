<script lang="ts">
  import IconoModulo from "./IconoModulo.svelte";
  import { MODULOS, type Modulo } from "../lib/navegacion";

  let {
    actual,
    contadores,
    conRaspberry,
    ir,
  }: { actual: Modulo; contadores: Record<string, number>; conRaspberry: boolean; ir: (m: Modulo) => void } = $props();

  const arriba = $derived(MODULOS.filter((m) => m.id !== "ajustes" && (m.id !== "raspberry" || conRaspberry)));
  // Solo el más urgente va en cobre; los demás contadores quedan en gris.
  const urgente = $derived((["raspberry", "pendientes", "correo", "postulaciones"] as Modulo[]).find((m) => contadores[m]));
  const ajustes = MODULOS.find((m) => m.id === "ajustes")!;
</script>

{#snippet boton(m: (typeof MODULOS)[number])}
  {@const n = contadores[m.id] ?? 0}
  <li class:activo={actual === m.id}>
    <button
      aria-label={n ? `${m.nombre}, ${n} sin atender` : m.nombre}
      aria-current={actual === m.id ? "page" : undefined}
      onclick={() => ir(m.id)}
    >
      <IconoModulo icono={m.icono} tam={36} activo={actual === m.id} />
      <span class="nombre">{m.nombre}</span>
      {#if n}<span class="globo" class:urgente={m.id === urgente} aria-hidden="true">{n > 99 ? "99+" : n}</span>{/if}
    </button>
  </li>
{/snippet}

<nav aria-label="Módulos" data-tauri-drag-region>
  <ul>
    {#each arriba as m, i (m.id)}
      {@render boton(m)}
      {#if i === 0}<li class="separador" aria-hidden="true"></li>{/if}
    {/each}
  </ul>
  <ul>{@render boton(ajustes)}</ul>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    flex: none;
    width: var(--riel-ancho);
    padding: var(--esp-3) 0;
    overflow-y: auto;
    scrollbar-width: none;
    background: var(--capa);
    border-right: 1px solid var(--borde);
  }
  ul {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--esp-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    justify-content: center;
    width: 100%;
  }
  .separador {
    width: 28px;
    height: 1px;
    margin: var(--esp-1) 0;
    background: var(--borde-fuerte);
  }
  button {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    width: 100%;
    padding: 3px 0;
    border: 0;
    border-radius: 13px;
    background: none;
    color: var(--texto-2);
    transition: transform var(--rapido) var(--curva);
  }
  /* Los inactivos van sin cuadro: solo el icono, para que el activo destaque. */
  button :global(.cuadro:not(.activo)) {
    border-color: transparent;
    background: transparent;
    color: var(--texto-2);
  }
  button:hover :global(.cuadro:not(.activo)) {
    background: var(--tarjeta-2);
    color: var(--texto);
  }
  .nombre {
    font-size: var(--t-xs);
    line-height: 1.3;
  }
  button:hover .nombre {
    color: var(--texto);
  }
  .activo .nombre {
    color: var(--acento);
    font-weight: 600;
  }
  button:active {
    transform: scale(0.94);
  }
  .globo {
    position: absolute;
    top: -2px;
    left: calc(50% + 6px);
    min-width: 20px;
    height: 20px;
    padding: 0 5px;
    border: 2px solid var(--capa);
    border-radius: 10px;
    background: #3a3a3c;
    color: var(--texto);
    font-size: var(--t-xs);
    font-weight: 600;
    line-height: 16px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .urgente {
    background: var(--acento);
    color: var(--sobre-acento);
  }
</style>
