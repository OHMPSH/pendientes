<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import FilaPendiente from "../componentes/FilaPendiente.svelte";
  import Boton from "../componentes/Boton.svelte";
  import * as api from "../lib/api";
  import type { Pendiente, Prioridad } from "../lib/tipos";

  let lista: Pendiente[] = $state([]);
  api.pendientes().then((p) => (lista = [...p]));

  let titulo = $state("");
  let limite = $state("");
  let prioridad: Prioridad = $state(2);
  let verHechos = $state(false);

  const hoy = new Date().toISOString().slice(0, 10);
  const abiertos = $derived(lista.filter((p) => !p.hecho));
  const grupos = $derived([
    { nombre: "Vencidos", items: abiertos.filter((p) => p.limite && p.limite < hoy) },
    {
      nombre: "Próximos",
      items: abiertos
        .filter((p) => p.limite && p.limite >= hoy)
        .sort((a, b) => a.limite!.localeCompare(b.limite!)),
    },
    { nombre: "Sin fecha", items: abiertos.filter((p) => !p.limite) },
  ]);
  const hechos = $derived(lista.filter((p) => p.hecho));

  async function agregar(e: SubmitEvent) {
    e.preventDefault();
    if (!titulo.trim()) return;
    const nuevo = await api.guardarPendiente({ titulo: titulo.trim(), detalle: "", limite: limite || null, prioridad });
    lista = [nuevo, ...lista];
    titulo = "";
    limite = "";
  }

  async function guardar(p: Pendiente) {
    await api.guardarPendiente(p);
    lista = lista.map((x) => (x.id === p.id ? p : x));
  }
</script>

<div class="pagina">
  <Encabezado titulo="Pendientes" subtitulo="{abiertos.length} por hacer. Los de evaluaciones y entrevistas se crean solos." />

  <form class="nuevo" onsubmit={agregar}>
    <label class="campo">
      <span class="oculto-visual">Nuevo pendiente</span>
      <input placeholder="Nuevo pendiente, por ejemplo «Llamar a la reclutadora»" bind:value={titulo} />
    </label>
    <label>
      <span class="oculto-visual">Fecha límite</span>
      <input type="date" bind:value={limite} />
    </label>
    <label>
      <span class="oculto-visual">Prioridad</span>
      <select bind:value={prioridad}>
        <option value={3}>Alta</option>
        <option value={2}>Media</option>
        <option value={1}>Baja</option>
      </select>
    </label>
    <Boton tipo="principal" icono="mas" deshabilitado={!titulo.trim()}>Agregar</Boton>
  </form>

  {#each grupos as g (g.nombre)}
    {#if g.items.length}
      <section>
        <h2>{g.nombre} <span>{g.items.length}</span></h2>
        <ul>
          {#each g.items as p (p.id)}<FilaPendiente {p} {guardar} />{/each}
        </ul>
      </section>
    {/if}
  {/each}

  {#if abiertos.length === 0}
    <p class="vacio">No tienes pendientes. Cuando llegue una evaluación o entrevista aparecerá aquí.</p>
  {/if}

  {#if hechos.length}
    <section>
      <button class="ver-hechos" aria-expanded={verHechos} onclick={() => (verHechos = !verHechos)}>
        {verHechos ? "Ocultar" : "Mostrar"} hechos ({hechos.length})
      </button>
      {#if verHechos}
        <ul>
          {#each hechos as p (p.id)}<FilaPendiente {p} {guardar} />{/each}
        </ul>
      {/if}
    </section>
  {/if}
</div>

<style>
  .pagina {
    max-width: 920px;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
  }
  .nuevo {
    display: flex;
    gap: var(--esp-2);
    margin-bottom: var(--esp-5);
  }
  .campo {
    flex: 1;
  }
  input,
  select {
    width: 100%;
    height: 36px;
    padding: 0 var(--esp-3);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: var(--superficie);
  }
  input:focus,
  select:focus {
    border-color: var(--acento);
    outline: 0;
  }
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin-bottom: var(--esp-2);
    font-size: var(--t-m);
  }
  h2 span {
    color: var(--texto-3);
    font-weight: 500;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--borde);
    border-radius: var(--radio-panel);
    background: var(--superficie);
  }
  .ver-hechos {
    margin-bottom: var(--esp-2);
    padding: 0;
    border: 0;
    background: none;
    color: var(--acento);
    font-weight: 600;
  }
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
  }
</style>
