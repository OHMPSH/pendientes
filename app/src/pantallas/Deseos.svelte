<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import FormDeseo from "../componentes/FormDeseo.svelte";
  import Icono from "../componentes/Icono.svelte";
  import Boton from "../componentes/Boton.svelte";
  import DetalleDeseo from "../componentes/DetalleDeseo.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { confirmar } from "../lib/confirmar.svelte";
  import { modulo } from "../lib/navegacion";
  import { cuantos, dinero } from "../lib/texto";
  import type { Deseo, DeseoNuevo, TipoDeseo } from "../lib/tipos";

  let { vista, alCambiar }: { vista: string; alCambiar: () => void } = $props();

  let todos: Deseo[] = $state([]);
  let elegido: Deseo | null = $state(null);
  let creando = $state(false);
  const carga = new Carga(async () => {
    todos = [...(await api.deseos())];
  });

  const nombre = $derived(modulo("deseos").vistas.find((v) => v.id === vista)?.nombre ?? "");
  const lista = $derived(
    todos
      .filter((d) => (vista === "cumplidos" ? d.cumplido : !d.cumplido && (vista === "todos" || d.tipo === vista)))
      .sort((a, b) => b.prioridad - a.prioridad),
  );
  const totalCompras = $derived(
    todos.filter((d) => !d.cumplido && d.tipo === "comprar").reduce((s, d) => s + (d.precio ?? 0), 0),
  );
  const subtitulo = $derived(
    carga.estado !== "lista"
      ? ""
      : vista === "cumplidos"
      ? cuantos(lista.length, "cumplido", "cumplidos")
      : vista === "comprar" || vista === "todos"
        ? `${lista.length} en la lista. Lo que quieres comprar suma unos ${dinero(totalCompras)}.`
        : `${lista.length} en la lista`,
  );
  const iconoTipo = (t: TipoDeseo) => (t === "comprar" ? "pago" : t);

  async function crear(n: DeseoNuevo) {
    todos = [await api.guardarDeseo(n), ...todos];
    creando = false;
    alCambiar();
  }

  async function guardar(d: Deseo) {
    await api.guardarDeseo(d);
    todos = todos.map((x) => (x.id === d.id ? d : x));
    elegido = d.cumplido === (vista === "cumplidos") ? d : null;
    alCambiar();
  }

  async function eliminar(d: Deseo) {
    const si = await confirmar({
      titulo: "¿Eliminar deseo?",
      texto: `Se eliminará «${d.nombre}»${d.nota ? " y su nota" : ""}. No se puede deshacer.`,
      boton: "Eliminar",
    });
    if (!si) return;
    await api.eliminarDeseo(d.id);
    todos = todos.filter((x) => x.id !== d.id);
    elegido = null;
    mostrarAviso("Deseo eliminado.");
    alCambiar();
  }
</script>

<div class="contenedor">
  <div class="pagina">
    <Encabezado titulo={nombre} {subtitulo}>
      {#snippet acciones()}
        {#if !creando}<Boton tipo="principal" icono="mas" onclick={() => (creando = true)}>Nuevo deseo</Boton>{/if}
      {/snippet}
    </Encabezado>

    {#if creando}
      <FormDeseo tipo={vista === "todos" || vista === "cumplidos" ? "comprar" : (vista as TipoDeseo)} guardar={crear} cancelar={() => (creando = false)} />
    {/if}

    <Cargando {carga} filas={8} alto={132} columnas="repeat(auto-fill, minmax(190px, 1fr))">
    {#if lista.length === 0}
      <p class="vacio">{vista === "cumplidos" ? "Cuando cumplas un deseo aparecerá aquí." : "Todavía no hay deseos en esta lista."}</p>
    {:else}
      <ul class="rejilla">
        {#each lista as d (d.id)}
          <li>
            <button class="tarjeta" class:elegido={elegido?.id === d.id} onclick={() => (elegido = d)}>
              <span class="arriba">
                <Icono nombre={iconoTipo(d.tipo)} tam={24} />
                {#if d.prioridad === 3}<span class="alta"><Icono nombre="estrella" tam={14} />Prioridad alta</span>{/if}
              </span>
              <span class="nombre">{d.nombre}</span>
              <span class="precio" class:sin={!d.precio}>{d.precio ? dinero(d.precio) : "Sin precio"}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    </Cargando>
  </div>

  {#if elegido}
    <DetalleDeseo deseo={elegido} {guardar} {eliminar} cerrar={() => (elegido = null)} />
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
    flex: 1;
    min-width: 0;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
    overflow-y: auto;
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: var(--esp-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .rejilla button {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-height: 132px;
    padding: var(--esp-4);
    text-align: left;
    transition: border-color var(--rapido) var(--curva);
  }
  .rejilla button:hover {
    border-color: rgba(255, 255, 255, 0.24);
  }
  .rejilla button.elegido {
    border-color: var(--acento);
    background: var(--acento-fondo);
  }
  .arriba {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--esp-3);
    color: var(--texto-2);
  }
  .alta {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--acento);
    font-size: var(--t-xs);
    font-weight: 600;
  }
  .nombre {
    line-height: 1.3;
  }
  .precio {
    margin-top: auto;
    padding-top: var(--esp-2);
    font-size: var(--t-xl);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .precio.sin {
    color: var(--texto-2);
    font-size: var(--t-m);
    font-weight: 400;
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
