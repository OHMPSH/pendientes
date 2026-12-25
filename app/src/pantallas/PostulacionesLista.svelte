<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import TablaVacantes from "../componentes/TablaVacantes.svelte";
  import PanelDetalle from "../componentes/PanelDetalle.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { ETAPAS } from "../lib/estados";
  import * as api from "../lib/api";
  import { cuantos, normalizar } from "../lib/texto";
  import { ESTADOS, PLATAFORMAS, type Vacante } from "../lib/tipos";

  /** Activas oculta las cerradas; Todas permite verlas con la casilla. */
  let { soloActivas, etapa = $bindable("") }: { soloActivas: boolean; etapa?: string } = $props();

  let todas: Vacante[] = $state([]);
  let conTrabajo = $state(false);
  const carga = new Carga(async () => {
    const [v, m] = await Promise.all([api.vacantes(), api.modoTrabajo()]);
    todas = v;
    conTrabajo = m.conTrabajo;
  });

  let busqueda = $state("");
  let plataforma = $state("");
  let estado = $state("");
  let marcarCerradas = $state(true);
  const verCerradas = $derived(!soloActivas && marcarCerradas);
  let elegida: Vacante | null = $state(null);

  const filas = $derived.by(() => {
    const q = normalizar(busqueda.trim());
    const deEtapa = ETAPAS.find((e) => e.nombre === etapa)?.estados;
    return todas
      .filter(
        (v) =>
          (verCerradas || v.activa) &&
          (!plataforma || v.plataforma === plataforma) &&
          (!estado || v.estado === estado) &&
          (!deEtapa || deEtapa.includes(v.estado)) &&
          (!q || normalizar(`${v.puesto} ${v.empresa} ${v.lugar}`).includes(q)),
      )
      .sort((a, b) => Number(b.activa) - Number(a.activa) || b.actualizado.localeCompare(a.actualizado));
  });
  const activas = $derived(todas.filter((v) => v.activa).length);
</script>

<div class="contenedor">
  <div class="pagina">
    <Encabezado titulo={soloActivas ? "Activas" : "Todas"} subtitulo={conTrabajo
        ? `Solo las que pagan más: ${activas} activas de ${todas.length}. Las demás siguen en tu Excel; el monto se cambia en Ajustes.`
        : `${activas} activas de ${todas.length} en tu Excel.`} />

    <Cargando {carga} filas={9} alto={44}>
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
        <select bind:value={estado} onchange={() => (etapa = "")}>
          <option value="">Todos los estados</option>
          {#each ESTADOS as e (e)}<option>{e}</option>{/each}
        </select>
      </label>
      {#if etapa}
        <button class="etapa" onclick={() => (etapa = "")} aria-label="Quitar el filtro de etapa: {etapa}">
          Etapa: {etapa}<Icono nombre="cerrar" tam={14} />
        </button>
      {/if}
      {#if !soloActivas}
        <label class="casilla">
          <input type="checkbox" bind:checked={marcarCerradas} />
          Mostrar cerradas
        </label>
      {/if}
      <span class="total">{cuantos(filas.length, "resultado", "resultados")}</span>
    </div>

    {#if filas.length}
      <TablaVacantes {filas} elegida={elegida?.id ?? null} alElegir={(v) => (elegida = v)} />
    {:else}
      <p class="vacio">Ninguna postulación coincide. Prueba con otra palabra o quita los filtros.</p>
    {/if}
    </Cargando>
  </div>

  {#if elegida}
    <PanelDetalle vacante={elegida} cerrar={() => (elegida = null)} />
  {/if}
</div>

<style>
  .contenedor {
    display: flex;
    height: 100%;
    /* El panel entra deslizándose: que no asome una barra horizontal. */
    overflow: hidden;
  }
  .pagina {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    padding: var(--arriba) var(--esp-6) var(--esp-5);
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
  .etapa {
    display: inline-flex;
    align-items: center;
    gap: var(--esp-2);
    height: 36px;
    padding: 0 var(--esp-3);
    border: 1px solid var(--acento-borde);
    border-radius: var(--radio-control);
    background: var(--acento-fondo);
    color: var(--acento-claro);
    font-weight: 600;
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
