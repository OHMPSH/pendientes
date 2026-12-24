<script lang="ts">
  import Icono from "./Icono.svelte";
  import { aviso, cerrarAviso, pausarAviso, reanudarAviso } from "../lib/avisos.svelte";

  function actuar() {
    const hacer = aviso.accion?.hacer;
    cerrarAviso();
    hacer?.();
  }
</script>

{#if aviso.texto}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="aviso"
    class:error={aviso.error}
    role={aviso.error ? "alert" : "status"}
    onpointerenter={pausarAviso}
    onpointerleave={reanudarAviso}
    onfocusin={pausarAviso}
    onfocusout={reanudarAviso}
  >
    <p>{aviso.texto}</p>
    {#if aviso.accion}<button class="accion" onclick={actuar}>{aviso.accion.texto}</button>{/if}
    <button class="cerrar" onclick={cerrarAviso} aria-label="Cerrar aviso"><Icono nombre="cerrar" tam={16} /></button>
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
    border: 1px solid var(--borde-fuerte);
    border-radius: var(--radio-control);
    background: var(--tarjeta-2);
    box-shadow: 0 16px 32px -12px rgba(0, 0, 0, 0.8);
    animation: subir var(--medio) var(--curva);
  }
  .error {
    border-color: var(--peligro);
  }
  .accion {
    flex: none;
    height: 32px;
    padding: 0 var(--esp-3);
    border: 0;
    border-radius: var(--radio-control);
    background: var(--acento-fondo);
    color: var(--acento-claro);
    font-weight: 600;
  }
  .accion:hover {
    background: var(--acento-borde);
  }
  .cerrar {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 32px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--texto-2);
  }
  .cerrar:hover {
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
