<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import FilaPendiente from "../componentes/FilaPendiente.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { confirmar } from "../lib/confirmar.svelte";
  import * as api from "../lib/api";
  import { modulo } from "../lib/navegacion";
  import { cuantos, diaLocal } from "../lib/texto";
  import { LISTAS, type Lista, type Pendiente, type Prioridad } from "../lib/tipos";

  let { vista, foco, alCambiar }: { vista: string; foco?: number; alCambiar: () => void } = $props();

  let lista: Pendiente[] = $state([]);
  const carga = new Carga(async () => {
    lista = [...(await api.pendientes())];
  });

  const hoy = diaLocal();
  const esLista = $derived((LISTAS as string[]).includes(vista));
  const nombre = $derived(modulo("pendientes").vistas.find((v) => v.id === vista)?.nombre ?? "");

  let titulo = $state("");
  let limite = $state("");
  let prioridad: Prioridad = $state(2);
  let destino: Lista = $state("Personal");
  // Al abrir una lista o "Hoy", el formulario se ajusta a esa vista.
  $effect(() => {
    if (esLista) destino = vista as Lista;
    limite = vista === "hoy" ? hoy : "";
    prioridad = vista === "alta" ? 3 : 2;
  });

  const porFecha = (a: Pendiente, b: Pendiente) => (a.limite ?? "9").localeCompare(b.limite ?? "9") || b.prioridad - a.prioridad;
  const abiertos = $derived(lista.filter((p) => !p.hecho));

  /** Secciones de la vista abierta. */
  const secciones = $derived.by((): { nombre: string; items: Pendiente[] }[] => {
    if (vista === "hechos") return [{ nombre: "", items: lista.filter((p) => p.hecho) }];
    let base = abiertos;
    if (vista === "hoy") base = base.filter((p) => p.limite && p.limite <= hoy);
    if (vista === "programados") base = base.filter((p) => p.limite);
    if (vista === "alta") base = base.filter((p) => p.prioridad === 3);
    if (esLista) base = base.filter((p) => p.lista === vista);
    base = [...base].sort(porFecha);
    if (vista === "hoy" || vista === "alta") return [{ nombre: "", items: base }];
    return [
      { nombre: "Vencidos", items: base.filter((p) => p.limite && p.limite < hoy) },
      { nombre: "Hoy", items: base.filter((p) => p.limite === hoy) },
      { nombre: "Próximos", items: base.filter((p) => p.limite && p.limite > hoy) },
      { nombre: "Sin fecha", items: base.filter((p) => !p.limite) },
    ];
  });
  const total = $derived(secciones.reduce((s, x) => s + x.items.length, 0));

  async function agregar(e: SubmitEvent) {
    e.preventDefault();
    if (!titulo.trim()) return;
    const nuevo = await api.guardarPendiente({ titulo: titulo.trim(), detalle: "", limite: limite || null, prioridad, lista: destino });
    lista = [nuevo, ...lista.filter((x) => x.id !== nuevo.id)];
    titulo = "";
    alCambiar();
  }

  async function guardar(p: Pendiente) {
    await api.guardarPendiente(p);
    lista = lista.map((x) => (x.id === p.id ? p : x));
    alCambiar();
  }

  async function eliminar(p: Pendiente) {
    const si = await confirmar({
      titulo: "¿Eliminar pendiente?",
      texto: `Se eliminará «${p.titulo}». No se puede deshacer.`,
      boton: "Eliminar",
    });
    if (!si) return;
    await api.eliminarPendiente(p.id);
    lista = lista.filter((x) => x.id !== p.id);
    mostrarAviso("Pendiente eliminado.");
    alCambiar();
  }
</script>

<div class="pagina">
  <Encabezado titulo={nombre} subtitulo={carga.estado !== "lista" ? "" : vista === "hechos" ? cuantos(total, "terminado", "terminados") : `${total} por hacer`} />

  {#if vista !== "hechos"}
    <form class="nuevo tarjeta" onsubmit={agregar}>
      <label class="etiqueta texto">
        <span>Nuevo pendiente</span>
        <input class="campo" placeholder="Por ejemplo, renovar la credencial" bind:value={titulo} />
      </label>
      <label class="etiqueta">
        <span>Lista</span>
        <select class="campo" bind:value={destino}>
          {#each LISTAS as l (l)}<option>{l}</option>{/each}
        </select>
      </label>
      <label class="etiqueta">
        <span>Fecha límite</span>
        <input class="campo" type="date" bind:value={limite} />
      </label>
      <label class="etiqueta">
        <span>Prioridad</span>
        <select class="campo" bind:value={prioridad}>
          <option value={3}>Alta</option>
          <option value={2}>Media</option>
          <option value={1}>Baja</option>
        </select>
      </label>
      <Boton tipo="principal" enviar icono="mas" deshabilitado={!titulo.trim()}>Agregar</Boton>
    </form>
  {/if}

  <Cargando {carga} filas={5}>
  {#each secciones as s (s.nombre)}
    {#if s.items.length}
      <section>
        {#if s.nombre}<h2>{s.nombre} <span>{s.items.length}</span></h2>{/if}
        <ul class="tarjeta">
          {#each s.items as p (p.id)}<FilaPendiente {p} {guardar} {eliminar} destacado={p.id === foco} />{/each}
        </ul>
      </section>
    {/if}
  {/each}

  {#if total === 0}
    <p class="vacio">
      {vista === "hechos" ? "Aún no terminas ningún pendiente." : "Nada por aquí. Agrega uno arriba o deja que lleguen desde tus correos."}
    </p>
  {/if}
  </Cargando>
</div>

<style>
  .pagina {
    max-width: 960px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
  }
  .nuevo {
    display: flex;
    align-items: flex-end;
    gap: var(--esp-3);
    margin-bottom: var(--esp-5);
    padding: var(--esp-4);
  }
  .texto {
    flex: 1;
  }
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    font-size: var(--t-l);
  }
  h2 span {
    color: var(--texto-3);
    font-weight: 500;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
    .nuevo {
      flex-wrap: wrap;
    }
    .texto {
      flex-basis: 100%;
    }
  }
</style>
