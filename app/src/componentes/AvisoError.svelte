<script lang="ts">
  import Icono from "./Icono.svelte";
  import { cerrarError, error } from "../lib/errores.svelte";
</script>

{#if error.texto}
  <div class="aviso" role="alert">
    <p>{error.texto}</p>
    <button onclick={cerrarError} aria-label="Cerrar aviso"><Icono nombre="cerrar" tam={16} /></button>
  </div>
{/if}

<style>
  .aviso {
    position: fixed;
    right: var(--esp-5);
    bottom: var(--esp-5);
    z-index: 10;
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    max-width: min(520px, calc(100vw - 2 * var(--esp-5)));
    padding: var(--esp-3) var(--esp-3) var(--esp-3) var(--esp-4);
    border: 1px solid var(--acento-borde);
    border-radius: var(--radio-control);
    background: var(--tarjeta-2);
    box-shadow: 0 16px 32px -12px rgba(0, 0, 0, 0.8);
    animation: subir var(--medio) var(--curva);
  }
  p {
    font-size: var(--t-s);
  }
  button {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--texto-2);
  }
  button:hover {
    background: var(--superficie-2);
    color: var(--texto);
  }
  @keyframes subir {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
