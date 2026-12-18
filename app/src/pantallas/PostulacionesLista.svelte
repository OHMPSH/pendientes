<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import TablaVacantes from "../componentes/TablaVacantes.svelte";
  import PanelDetalle from "../componentes/PanelDetalle.svelte";
  import Icono from "../componentes/Icono.svelte";
  import * as api from "../lib/api";
  import { normalizar } from "../lib/texto";
  import { ESTADOS, PLATAFORMAS, type Vacante } from "../lib/tipos";

  /** Activas oculta las cerradas; Todas permite verlas con la casilla. */
  let { soloActivas }: { soloActivas: boolean } = $props();

  let todas: Vacante[] = $state([]);
  api.vacantes().then((v) => (todas = v));

  let busqueda = $state("");
  let plataforma = $state("");
  let estado = $state("");
  let marcarCerradas = $state(true);
  const verCerradas = $derived(!soloActivas && marcarCerradas);
  let elegida: Vacante | null = $state(null);

  const filas = $derived.by(() => {
    const q = normalizar(busqueda.trim());
    return todas
      .filter(
        (v) =>
          (verCerradas || v.activa) &&
          (!plataforma || v.plataforma === plataforma) &&
          (!estado || v.estado === estado) &&
          (!q || normalizar(`${v.puesto} ${v.empresa} ${v.lugar}`).includes(q)),
      )
      .sort((a, b) => Number(b.activa) - Number(a.activa) || b.actualizado.localeCompare(a.actualizado));
  });
  const activas = $derived(todas.filter((v) => v.activa).length);
</script>

<div class="contenedor">
  <div class="pagina">
    <Encabezado titulo={soloActivas ? "Activas" : "Todas"} subtitulo="{activas} activas de {todas.length} en tu Excel." />

    <div class="filtros">
      <label class="buscar">
        <Icono nombre="buscar" tam={18} />
        <span class="oculto-visual">Buscar</span>
        <input type="search" placeholder="Buscar puesto, empresa o lugar" bind:value={busqueda} />
      </label>
      <label>
        <span class="oculto-visual">Plataforma</span>
        <select bind:value={plataforma}>
          <option value="">Todas las plataformas</option>
          {#each PLATAFORMAS as p (p)}<option>{p}</option>{/each}
        </select>
      </label>
      <label>
        <span class="oculto-visual">Estado</span>
        <select bind:value={estado}>
          <option value="">Todos los estados</option>
          {#each ESTADOS as e (e)}<option>{e}</option>{/each}
        </select>
      </label>
      {#if !soloActivas}
        <label class="casilla">
          <input type="checkbox" bind:checked={marcarCerradas} />
          Mostrar cerradas
        </label>
      {/if}
      <span class="total">{filas.length} resultados</span>
    </div>

    {#if filas.length}
      <TablaVacantes {filas} elegida={elegida?.id ?? null} alElegir={(v) => (elegida = v)} />
    {:else}
      <p class="vacio">Ninguna postulación coincide. Prueba con otra palabra o quita los filtros.</p>
    {/if}
  </div>

  {#if elegida}
    <PanelDetalle vacante={elegida} cerrar={() => (elegida = null)} />
  {/if}
</div>

<style>
  .contenedor {
    display: flex;
    height: 100%;
  }
  .pagina {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    padding: var(--esp-6) var(--esp-6) var(--esp-5);
  }
  .filtros {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--esp-2);
    margin-bottom: var(--esp-4);
  }
  .buscar {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    flex: 1 1 260px;
    height: 36px;
    padding: 0 var(--esp-3);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
    color: var(--texto-3);
  }
  .buscar:focus-within {
    border-color: var(--acento);
  }
  .buscar input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
  }
  select {
    height: 36px;
    padding: 0 var(--esp-3);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
  }
  .casilla {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    padding: 0 var(--esp-2);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .casilla input {
    accent-color: var(--tinte);
  }
  .total {
    margin-left: auto;
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  .vacio {
    padding: var(--esp-6) 0;
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
  }
</style>
