<script lang="ts">
  // Fallas de los servicios de la Raspberry: las que siguen y las que no se han visto.
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import { corta, horaDe } from "../lib/texto";
  import type { Falla } from "../lib/tipos";

  let { fallas, ver, alVer }: { fallas: Falla[]; ver?: () => void; alVer: () => void } = $props();

  const siguen = $derived(fallas.filter((f) => !f.hasta).length);
  let guardando = $state(false);
  async function entendido() {
    guardando = true;
    try {
      await api.vistoFallas();
      alVer();
    } catch {
      // El motivo ya se muestra en la franja de aviso.
    } finally {
      guardando = false;
    }
  }
  function cuando(f: Falla) {
    const desde = `${corta(f.desde)}, ${horaDe(f.desde)}`;
    return f.hasta ? `Ya volvió. Falló el ${desde} y se arregló a las ${horaDe(f.hasta)}` : `Sigue fallando desde el ${desde}`;
  }
</script>

{#if fallas.length}
  <section class="tarjeta" class:siguen role="alert">
    <h2>{siguen ? "Algo falla en la Raspberry" : "Hubo una falla en la Raspberry"}</h2>
    <ul>
      {#each fallas as f (f.id)}
        <li>
          <strong>{f.nombre}</strong>{#if f.detalle}<span>{f.detalle}</span>{/if}
          <small>{cuando(f)}</small>
        </li>
      {/each}
    </ul>
    <div class="acciones">
      {#if ver}<Boton onclick={ver}>Ver la Raspberry</Boton>{/if}
      {#if siguen < fallas.length}<Boton deshabilitado={guardando} onclick={entendido}>Entendido</Boton>{/if}
    </div>
  </section>
{/if}

<style>
  section {
    margin: 0 0 var(--esp-5);
    padding: var(--esp-4) var(--esp-5);
  }
  .siguen {
    border-color: var(--peligro);
  }
  h2 {
    margin: 0 0 var(--esp-2);
    font-size: var(--t-l);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    gap: 2px;
    padding: var(--esp-2) 0;
  }
  span,
  small {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .acciones {
    display: flex;
    gap: var(--esp-2);
    margin-top: var(--esp-2);
  }
  .acciones:empty {
    display: none;
  }
</style>
