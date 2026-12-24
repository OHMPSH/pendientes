<script lang="ts">
  import Boton from "./Boton.svelte";
  import { contestar, dialogo } from "../lib/confirmar.svelte";

  let ventana: HTMLDialogElement | undefined = $state();
  // Se abre como ventana modal: el navegador retiene el foco y lo devuelve al cerrar.
  $effect(() => {
    if (dialogo.pregunta) ventana?.showModal();
  });
</script>

{#if dialogo.pregunta}
  {@const p = dialogo.pregunta}
  <dialog
    bind:this={ventana}
    aria-labelledby="confirmar-titulo"
    aria-describedby="confirmar-texto"
    oncancel={(e) => (e.preventDefault(), contestar(false))}
    onclick={(e) => e.target === ventana && contestar(false)}
    onkeydown={(e) => e.stopPropagation()}
  >
    <div class="contenido">
      <header>
        <h2 id="confirmar-titulo">{p.titulo}</h2>
        <Boton tipo="sutil" icono="cerrar" titulo="Cerrar" onclick={() => contestar(false)} />
      </header>
      <p id="confirmar-texto">{p.texto}</p>
      <footer>
        <Boton onclick={() => contestar(false)}>Cancelar</Boton>
        <Boton tipo="peligro" onclick={() => contestar(true)}>{p.boton}</Boton>
      </footer>
    </div>
  </dialog>
{/if}

<style>
  dialog {
    width: min(420px, calc(100vw - 2 * var(--esp-5)));
    padding: 0;
    border: 1px solid var(--borde-fuerte);
    border-radius: var(--radio-panel);
    background: var(--tarjeta-2);
    color: var(--texto);
    animation: entrar var(--medio) var(--curva);
  }
  dialog::backdrop {
    background: rgba(0, 0, 0, 0.6);
  }
  .contenido {
    padding: var(--esp-4) var(--esp-4) var(--esp-4) var(--esp-5);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-3);
  }
  h2 {
    font-size: var(--t-xl);
  }
  p {
    margin: var(--esp-1) var(--esp-2) var(--esp-5) 0;
    color: var(--texto-2);
    overflow-wrap: anywhere;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
  @keyframes entrar {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
