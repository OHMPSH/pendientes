<script lang="ts">
  import { untrack } from "svelte";
  import Boton from "./Boton.svelte";
  import type { Deseo, DeseoNuevo, Prioridad, TipoDeseo } from "../lib/tipos";

  /** Sirve para crear (sin `deseo`) y para editar uno. */
  let {
    deseo,
    tipo = "comprar",
    guardar,
    cancelar,
  }: { deseo?: Deseo; tipo?: TipoDeseo; guardar: (d: DeseoNuevo) => Promise<void>; cancelar: () => void } = $props();

  let n = $state(
    untrack(() => ({
      nombre: deseo?.nombre ?? "",
      tipo: deseo?.tipo ?? tipo,
      precio: (deseo?.precio ?? null) as number | null,
      enlace: deseo?.enlace ?? "",
      prioridad: deseo?.prioridad ?? (2 as Prioridad),
    })),
  );

  async function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!n.nombre.trim()) return;
    await guardar({
      ...n,
      nombre: n.nombre.trim(),
      precio: n.precio ? Math.round(n.precio) : null,
      enlace: n.enlace.trim(),
      nota: deseo?.nota ?? "",
    });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape cancela) -->
<form class="tarjeta" onsubmit={enviar} onkeydown={(e) => e.key === "Escape" && (e.stopPropagation(), cancelar())}>
  <label class="etiqueta ancho">
    <span>Qué quieres</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" bind:value={n.nombre} placeholder="Por ejemplo, cámara instantánea" autofocus />
  </label>
  <label class="etiqueta">
    <span>Tipo</span>
    <select class="campo" bind:value={n.tipo}>
      <option value="comprar">Comprar</option>
      <option value="viaje">Viaje</option>
      <option value="aprender">Aprender</option>
      <option value="meta">Meta</option>
    </select>
  </label>
  <label class="etiqueta">
    <span>Precio en pesos (opcional)</span>
    <input class="campo" type="number" min="0" step="any" bind:value={n.precio} placeholder="1500" />
  </label>
  <label class="etiqueta">
    <span>Prioridad</span>
    <select class="campo" bind:value={n.prioridad}>
      <option value={3}>Alta</option>
      <option value={2}>Media</option>
      <option value={1}>Baja</option>
    </select>
  </label>
  <label class="etiqueta ancho">
    <span>Enlace (opcional)</span>
    <input class="campo" type="url" bind:value={n.enlace} placeholder="https://" />
  </label>
  <div class="botones">
    <Boton tipo="sutil" onclick={cancelar}>Cancelar</Boton>
    <Boton tipo="principal" enviar deshabilitado={!n.nombre.trim()}>{deseo ? "Guardar cambios" : "Guardar deseo"}</Boton>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--esp-3);
    margin-bottom: var(--esp-5);
    padding: var(--esp-4);
  }
  .ancho {
    grid-column: 1 / -1;
  }
  .botones {
    display: flex;
    grid-column: 1 / -1;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
</style>
