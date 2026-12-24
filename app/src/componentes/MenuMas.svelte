<script lang="ts">
  import { tick } from "svelte";
  import Icono from "./Icono.svelte";

  /** Menú «Más» con lo que se usa poco. «Eliminar» va al final, separado y en rojo. */
  let { de, editar, eliminar }: { de: string; editar: () => void; eliminar: () => void } = $props();

  let abierto = $state(false);
  let raiz: HTMLElement;
  let boton: HTMLButtonElement;
  const opciones = () => [...raiz.querySelectorAll<HTMLButtonElement>("[role=menuitem]")];

  async function alternar() {
    abierto = !abierto;
    if (abierto) {
      await tick();
      opciones()[0].focus();
    }
  }
  function elegir(accion: () => void) {
    abierto = false;
    boton.focus();
    accion();
  }
  function tecla(e: KeyboardEvent) {
    if (!abierto) return;
    if (e.key === "Escape") {
      // Solo cierra el menú, no el panel donde está.
      e.stopPropagation();
      abierto = false;
      boton.focus();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const o = opciones();
      const i = o.indexOf(document.activeElement as HTMLButtonElement);
      o[(i + (e.key === "ArrowDown" ? 1 : o.length - 1)) % o.length].focus();
    }
  }
</script>

<svelte:window onpointerdown={(e) => abierto && !raiz.contains(e.target as Node) && (abierto = false)} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="menu"
  bind:this={raiz}
  onkeydown={tecla}
  onfocusout={(e) => e.relatedTarget && !raiz.contains(e.relatedTarget as Node) && (abierto = false)}
>
  <button
    type="button"
    class="abrir"
    bind:this={boton}
    aria-label="Más opciones de {de}"
    title="Más opciones"
    aria-haspopup="menu"
    aria-expanded={abierto}
    onclick={alternar}
  >
    <Icono nombre="puntos" tam={18} />
  </button>
  {#if abierto}
    <div class="lista" role="menu" aria-label="Opciones de {de}">
      <button type="button" role="menuitem" onclick={() => elegir(editar)}>Editar</button>
      <button type="button" role="menuitem" class="eliminar" onclick={() => elegir(eliminar)}>Eliminar</button>
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
    flex: none;
  }
  .abrir {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    padding: 0;
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    color: var(--texto-2);
  }
  .abrir :global(path) {
    stroke-width: 3;
  }
  .abrir:hover,
  .abrir[aria-expanded="true"] {
    background: var(--superficie-2);
    color: var(--texto);
  }
  .lista {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 5;
    width: 160px;
    padding: var(--esp-1);
    border: 1px solid var(--borde-fuerte);
    border-radius: 16px;
    background: var(--tarjeta-2);
    box-shadow: 0 16px 32px -12px rgba(0, 0, 0, 0.8);
  }
  .lista button {
    display: block;
    width: 100%;
    height: 36px;
    padding: 0 var(--esp-3);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    text-align: left;
  }
  .lista button:hover,
  .lista button:focus-visible {
    background: var(--superficie-3);
  }
  .lista .eliminar {
    margin-top: var(--esp-2);
    color: var(--peligro);
  }
</style>
