<script lang="ts">
  import IconoModulo from "./IconoModulo.svelte";
  import { MODULOS, type Modulo } from "../lib/navegacion";

  let {
    actual,
    contadores,
    ir,
  }: { actual: Modulo; contadores: Record<string, number>; ir: (m: Modulo) => void } = $props();

  const arriba = MODULOS.filter((m) => m.id !== "ajustes");
  const ajustes = MODULOS.find((m) => m.id === "ajustes")!;
</script>

{#snippet boton(m: (typeof MODULOS)[number])}
  {@const n = contadores[m.id] ?? 0}
  <li class:activo={actual === m.id}>
    <button
      aria-label={n ? `${m.nombre}, ${n} sin atender` : m.nombre}
      aria-current={actual === m.id ? "page" : undefined}
      title={m.nombre}
      onclick={() => ir(m.id)}
    >
      <IconoModulo icono={m.icono} color={m.color} tam={42} />
      {#if n}<span class="globo" aria-hidden="true">{n > 99 ? "99+" : n}</span>{/if}
    </button>
  </li>
{/snippet}

<nav aria-label="Módulos">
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
    padding: var(--esp-4) 0;
    background: rgba(5, 6, 14, 0.55);
    border-right: 1px solid var(--borde);
  }
  ul {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--esp-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: relative;
    width: 100%;
    display: flex;
    justify-content: center;
  }
  /* Indicador a la izquierda, como Discord: punto al pasar, barra alta si está activo. */
  li::before {
    content: "";
    position: absolute;
    left: 0;
    top: 50%;
    width: 4px;
    height: 0;
    border-radius: 0 4px 4px 0;
    background: var(--texto);
    transform: translateY(-50%);
    transition: height var(--medio) var(--curva);
  }
  li:hover::before {
    height: 18px;
  }
  li.activo::before {
    height: 36px;
  }
  .separador {
    width: 32px;
    height: 2px;
    margin: var(--esp-1) 0;
    border-radius: 2px;
    background: var(--borde-luz);
  }
  .separador::before {
    display: none;
  }
  button {
    position: relative;
    padding: 3px;
    border: 0;
    border-radius: 16px;
    background: none;
    opacity: 0.78;
    filter: saturate(0.85);
    transition:
      opacity var(--rapido) var(--curva),
      filter var(--rapido) var(--curva),
      transform var(--rapido) var(--curva);
  }
  button:hover,
  .activo button {
    opacity: 1;
    filter: none;
  }
  button:active {
    transform: scale(0.94);
  }
  .globo {
    position: absolute;
    right: -4px;
    bottom: -3px;
    min-width: 20px;
    height: 20px;
    padding: 0 5px;
    border: 3px solid #0b0d1a;
    border-radius: 10px;
    background: #f23f5d;
    color: #fff;
    font-size: 11px;
    font-weight: 700;
    line-height: 14px;
    text-align: center;
  }
</style>
