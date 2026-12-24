<script lang="ts">
  import { untrack } from "svelte";
  import Boton from "./Boton.svelte";
  import { DIAS_CORTOS, DIAS_LARGOS } from "../lib/rutina";
  import type { Habito, HabitoNuevo } from "../lib/tipos";

  /** Sirve para crear (sin `habito`) y para editar uno. */
  let {
    habito,
    guardar,
    cancelar,
  }: { habito?: Habito; guardar: (h: HabitoNuevo) => Promise<void>; cancelar?: () => void } = $props();

  const vacio = () => ({ nombre: "", dias: [1, 2, 3, 4, 5], hora: "" });
  let n = $state(untrack(() => (habito ? { nombre: habito.nombre, dias: [...habito.dias], hora: habito.hora ?? "" } : vacio())));
  const listo = $derived(!!n.nombre.trim() && n.dias.length > 0);

  function alternar(d: number) {
    n.dias = n.dias.includes(d) ? n.dias.filter((x) => x !== d) : [...n.dias, d];
  }
  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!listo) return;
    await guardar({ nombre: n.nombre.trim(), dias: [...n.dias].sort(), hora: n.hora || null, color: habito?.color ?? "" });
    if (!habito) n = vacio();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape cancela) -->
<form onsubmit={enviar} onkeydown={(e) => e.key === "Escape" && cancelar?.()}>
  <label class="etiqueta nombre">
    <span>{habito ? "Hábito" : "Nuevo hábito"}</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" placeholder="Por ejemplo, estirar 10 minutos" bind:value={n.nombre} autofocus={!!habito} />
  </label>
  <div class="etiqueta" role="group" aria-label="Días">
    <span>Días</span>
    <div class="dias">
      {#each DIAS_CORTOS as d, i (i)}
        <button type="button" class:activo={n.dias.includes(i)} aria-pressed={n.dias.includes(i)} aria-label={DIAS_LARGOS[i]} onclick={() => alternar(i)}>{d}</button>
      {/each}
    </div>
  </div>
  <label class="etiqueta">
    <span>Recordatorio (opcional)</span>
    <input class="campo" type="time" bind:value={n.hora} />
  </label>
  <div class="botones">
    {#if cancelar}<Boton tipo="sutil" onclick={cancelar}>Cancelar</Boton>{/if}
    <Boton tipo="principal" enviar icono={habito ? undefined : "mas"} deshabilitado={!listo}>{habito ? "Guardar cambios" : "Agregar hábito"}</Boton>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--esp-3) var(--esp-4);
    width: 100%;
  }
  .nombre {
    flex: 1 1 240px;
  }
  .dias {
    display: flex;
    gap: 4px;
  }
  .dias button {
    width: 38px;
    height: 38px;
    padding: 0;
    border: 1px solid var(--borde-fuerte);
    border-radius: 50%;
    background: transparent;
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .dias button:hover {
    border-color: var(--acento-borde);
  }
  .dias button.activo {
    border-color: transparent;
    background: var(--acento);
    color: var(--sobre-acento);
  }
  .botones {
    display: flex;
    gap: var(--esp-2);
    margin-left: auto;
  }
</style>
