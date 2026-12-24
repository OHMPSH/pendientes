<script lang="ts">
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import FormMovimiento from "../componentes/FormMovimiento.svelte";
  import ListaMovimientos from "../componentes/ListaMovimientos.svelte";
  import { delMes, mesActual, mesLargo, pesos, total, type Hacer, type Presupuesto } from "../lib/presupuesto";

  let { p, hacer }: { p: Presupuesto; hacer: Hacer } = $props();
  let creando = $state(false);
  let mes = $state(mesActual());
  let filtro = $state("todos");

  const meses = $derived([...new Set([mesActual(), mes, ...p.movimientos.map((m) => m.dia.slice(0, 7))])].sort().reverse());
  const movs = $derived(delMes(p, mes));
  const lista = $derived(
    movs.filter(
      (m) => filtro === "todos" || m.tipo === filtro || (m.tipo === "egreso" && filtro === String(m.apartadoId)),
    ),
  );
</script>

<Encabezado titulo="Historial" subtitulo="Ingresos {pesos(total(movs, 'ingreso'))}, egresos {pesos(total(movs, 'egreso'))}">
  {#snippet acciones()}
    {#if !creando}<Boton tipo="principal" icono="mas" onclick={() => (creando = true)}>Nuevo movimiento</Boton>{/if}
  {/snippet}
</Encabezado>

{#if creando}<FormMovimiento {p} {hacer} cerrar={() => (creando = false)} />{/if}

<div class="filtros">
  <label class="etiqueta">
    <span>Mes</span>
    <select class="campo" bind:value={mes}>{#each meses as m (m)}<option value={m}>{mesLargo(m)}</option>{/each}</select>
  </label>
  <label class="etiqueta">
    <span>Mostrar</span>
    <select class="campo" bind:value={filtro}>
      <option value="todos">Todo</option>
      <option value="ingreso">Ingresos</option>
      <option value="egreso">Egresos</option>
      {#each p.apartados as a (a.id)}<option value={String(a.id)}>{a.nombre}</option>{/each}
    </select>
  </label>
</div>

{#if lista.length}
  <ListaMovimientos {p} {lista} {hacer} />
{:else}
  <p class="vacio">{movs.length ? "Nada con ese filtro en este mes." : "No hay movimientos en este mes."}</p>
{/if}

<style>
  .filtros {
    display: flex;
    flex-wrap: wrap;
    gap: var(--esp-3);
    margin-bottom: var(--esp-4);
  }
  .filtros select {
    min-width: 180px;
  }
</style>
