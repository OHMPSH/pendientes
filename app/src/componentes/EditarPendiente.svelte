<script lang="ts">
  import { untrack } from "svelte";
  import Boton from "./Boton.svelte";
  import { LISTAS, type Pendiente } from "../lib/tipos";

  /** Cambia el nombre, el detalle o la lista. La fecha y la prioridad se cambian en la fila. */
  let { p, guardar, cancelar }: { p: Pendiente; guardar: (p: Pendiente) => void; cancelar: () => void } = $props();

  let n = $state(untrack(() => ({ titulo: p.titulo, detalle: p.detalle, lista: p.lista })));

  function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (n.titulo.trim()) guardar({ ...p, ...n, titulo: n.titulo.trim(), detalle: n.detalle.trim() });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape cancela) -->
<form onsubmit={enviar} onkeydown={(e) => e.key === "Escape" && cancelar()}>
  <label class="etiqueta">
    <span>Pendiente</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" bind:value={n.titulo} autofocus />
  </label>
  <label class="etiqueta">
    <span>Detalle (opcional)</span>
    <input class="campo" bind:value={n.detalle} />
  </label>
  <label class="etiqueta">
    <span>Lista</span>
    <select class="campo" bind:value={n.lista}>
      {#each LISTAS as l (l)}<option>{l}</option>{/each}
    </select>
  </label>
  <div class="botones">
    <Boton tipo="sutil" onclick={cancelar}>Cancelar</Boton>
    <Boton tipo="principal" enviar deshabilitado={!n.titulo.trim()}>Guardar cambios</Boton>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: 2fr 2fr 1fr;
    gap: var(--esp-3);
    width: 100%;
    padding: var(--esp-2) 0;
  }
  .botones {
    display: flex;
    grid-column: 1 / -1;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
  @media (max-width: 1100px) {
    form {
      grid-template-columns: 1fr;
    }
  }
</style>
