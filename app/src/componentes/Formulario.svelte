<script lang="ts">
  import type { Snippet } from "svelte";
  import Boton from "./Boton.svelte";

  /** Tarjeta de formulario en rejilla, con Cancelar y Guardar. Escape cancela. */
  let {
    boton = "Guardar",
    listo,
    guardar,
    cancelar,
    children,
  }: { boton?: string; listo: boolean; guardar: () => Promise<void>; cancelar?: () => void; children: Snippet } = $props();

  let ocupado = $state(false);
  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!listo || ocupado) return;
    ocupado = true;
    // El error ya se muestra en la franja de aviso; el formulario se queda abierto.
    await guardar().catch(() => {});
    ocupado = false;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape cancela) -->
<form class="tarjeta" onsubmit={enviar} onkeydown={(e) => e.key === "Escape" && cancelar && (e.stopPropagation(), cancelar())}>
  {@render children()}
  <div class="botones">
    {#if cancelar}<Boton tipo="sutil" onclick={cancelar}>Cancelar</Boton>{/if}
    <Boton tipo="principal" enviar deshabilitado={!listo || ocupado}>{boton}</Boton>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
    gap: var(--esp-3);
    margin-bottom: var(--esp-4);
    padding: var(--esp-4);
  }
  form :global(.ancho) {
    grid-column: 1 / -1;
  }
  .botones {
    display: flex;
    grid-column: 1 / -1;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
</style>
