<script lang="ts">
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import type { Telefono } from "../lib/tipos";

  // null: no hay Raspberry o no contesta; sin ella no se puede vincular.
  let lista: Telefono[] | null = $state(null);
  let codigo = $state("");
  let pidiendo = $state(false);
  let porQuitar: number | null = $state(null);

  // Un error ya se muestra en la franja de aviso.
  const leer = () => api.telefonos().then((x) => (lista = x)).catch(() => {});
  leer();

  async function vincular() {
    pidiendo = true;
    try {
      codigo = await api.vincularTelefono();
    } catch {
      // El motivo ya se muestra en la franja de aviso.
    } finally {
      pidiendo = false;
    }
  }
  function listo() {
    codigo = "";
    leer();
  }
  async function quitar(id: number) {
    porQuitar = null;
    await api.desvincularTelefono(id).catch(() => {});
    await leer();
  }
</script>

{#if lista}
  <section>
    <h2>Teléfono</h2>
    <div class="grupo tarjeta">
      {#each lista as t (t.id)}
        <div class="fila">
          <div>
            <span class="nombre">{t.nombre}</span>
            <span class="ayuda">{porQuitar === t.id ? "Dejará de ver tus datos hasta que lo vincules otra vez." : t.detalle}</span>
          </div>
          {#if porQuitar === t.id}
            <span class="botones">
              <Boton tipo="peligro" onclick={() => quitar(t.id)}>Desvincular</Boton>
              <Boton tipo="sutil" onclick={() => (porQuitar = null)}>Cancelar</Boton>
            </span>
          {:else}
            <Boton tipo="sutil" onclick={() => (porQuitar = t.id)}>Desvincular</Boton>
          {/if}
        </div>
      {/each}
      <div class="fila">
        {#if codigo}
          <div role="status">
            <span class="codigo">{codigo}</span>
            <span class="ayuda">Escríbelo en el teléfono. Sirve una vez, durante 10 minutos.</span>
          </div>
          <Boton onclick={listo}>Listo</Boton>
        {:else}
          <div>
            <span class="nombre">Ver Pendientes en el teléfono</span>
            <span class="ayuda">Vincúlalo una vez y entra sin contraseña desde cualquier red.</span>
          </div>
          <Boton deshabilitado={pidiendo} onclick={vincular}>{pidiendo ? "Pidiendo código…" : "Vincular dispositivo"}</Boton>
        {/if}
      </div>
    </div>
  </section>
{/if}

<style>
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .fila {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-4);
    min-height: 60px;
    padding: var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  .fila:first-child {
    border-top: 0;
  }
  .fila > div {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .botones {
    display: flex;
    flex-shrink: 0;
    gap: var(--esp-2);
  }
  .nombre {
    font-weight: 500;
  }
  .ayuda {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .codigo {
    font-size: var(--t-xl);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.08em;
  }
</style>
