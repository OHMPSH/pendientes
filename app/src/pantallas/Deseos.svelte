<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import Portada from "../componentes/Portada.svelte";
  import Boton from "../componentes/Boton.svelte";
  import DetalleDeseo from "../componentes/DetalleDeseo.svelte";
  import * as api from "../lib/api";
  import { modulo } from "../lib/navegacion";
  import { dinero } from "../lib/texto";
  import type { Deseo, Prioridad, TipoDeseo } from "../lib/tipos";

  let { vista }: { vista: string } = $props();

  let todos: Deseo[] = $state([]);
  let elegido: Deseo | null = $state(null);
  let creando = $state(false);
  api.deseos().then((d) => (todos = [...d]));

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
    vista === "cumplidos"
      ? `${lista.length} cumplidos`
      : vista === "comprar" || vista === "todos"
        ? `${lista.length} en la lista. Lo que quieres comprar suma unos ${dinero(totalCompras)}.`
        : `${lista.length} en la lista`,
  );
  const iconoTipo = (t: TipoDeseo) => (t === "comprar" ? "pago" : t);

  // Campos del deseo nuevo.
  let n = $state({ nombre: "", tipo: "comprar" as TipoDeseo, precio: "", enlace: "", prioridad: 2 as Prioridad });
  $effect(() => {
    if (vista !== "todos" && vista !== "cumplidos") n.tipo = vista as TipoDeseo;
  });

  async function crear(e: SubmitEvent) {
    e.preventDefault();
    if (!n.nombre.trim()) return;
    const d = await api.guardarDeseo({
      nombre: n.nombre.trim(),
      tipo: n.tipo,
      precio: n.precio ? Number(n.precio) : null,
      enlace: n.enlace.trim(),
      prioridad: n.prioridad,
      nota: "",
    });
    todos = [d, ...todos];
    n.nombre = "";
    n.precio = "";
    n.enlace = "";
    creando = false;
  }

  async function guardar(d: Deseo) {
    await api.guardarDeseo(d);
    todos = todos.map((x) => (x.id === d.id ? d : x));
    elegido = d.cumplido && vista !== "cumplidos" ? null : d;
  }
</script>

<div class="contenedor">
  <div class="pagina">
    <Encabezado titulo={nombre} {subtitulo}>
      {#snippet acciones()}
        <Boton tipo="principal" icono="mas" onclick={() => (creando = !creando)}>Nuevo deseo</Boton>
      {/snippet}
    </Encabezado>

    {#if creando}
      <form class="nuevo vidrio" onsubmit={crear}>
        <label class="ancho">
          <span>Qué quieres</span>
          <!-- svelte-ignore a11y_autofocus -->
          <input class="campo" bind:value={n.nombre} placeholder="Por ejemplo, cámara instantánea" autofocus />
        </label>
        <label>
          <span>Tipo</span>
          <select class="campo" bind:value={n.tipo}>
            <option value="comprar">Comprar</option>
            <option value="viaje">Viaje</option>
            <option value="aprender">Aprender</option>
            <option value="meta">Meta</option>
          </select>
        </label>
        <label>
          <span>Precio aproximado</span>
          <input class="campo" type="number" min="0" step="50" bind:value={n.precio} placeholder="$" />
        </label>
        <label class="ancho">
          <span>Enlace (opcional)</span>
          <input class="campo" type="url" bind:value={n.enlace} placeholder="https://" />
        </label>
        <label>
          <span>Prioridad</span>
          <select class="campo" bind:value={n.prioridad}>
            <option value={3}>Alta</option>
            <option value={2}>Media</option>
            <option value={1}>Baja</option>
          </select>
        </label>
        <div class="botones">
          <Boton tipo="sutil" onclick={() => (creando = false)}>Cancelar</Boton>
          <Boton tipo="principal" deshabilitado={!n.nombre.trim()}>Guardar deseo</Boton>
        </div>
      </form>
    {/if}

    {#if lista.length === 0}
      <p class="vacio">{vista === "cumplidos" ? "Cuando cumplas un deseo aparecerá aquí." : "Todavía no hay deseos en esta lista."}</p>
    {:else}
      <ul class="rejilla">
        {#each lista as d (d.id)}
          <li>
            <button class:elegido={elegido?.id === d.id} onclick={() => (elegido = d)}>
              <Portada titulo={d.nombre} paleta={d.portada} icono={iconoTipo(d.tipo)} />
              <span class="nombre">{d.nombre}</span>
              <span class="precio">
                {d.precio ? dinero(d.precio) : "Sin precio"}
                {#if d.prioridad === 3}<span class="estrella" aria-label="Prioridad alta">★</span>{/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if elegido}
    <DetalleDeseo deseo={elegido} {guardar} cerrar={() => (elegido = null)} />
  {/if}
</div>

<style>
  .contenedor {
    display: flex;
    height: 100%;
  }
  .pagina {
    flex: 1;
    min-width: 0;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
    overflow-y: auto;
  }
  .nuevo {
    display: grid;
    grid-template-columns: 2fr 1fr 1fr;
    gap: var(--esp-3);
    margin-bottom: var(--esp-5);
    padding: var(--esp-4);
  }
  .nuevo label {
    display: flex;
    flex-direction: column;
    gap: var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .nuevo .ancho:last-of-type {
    grid-column: span 1;
  }
  .nuevo .campo {
    color: var(--texto);
    font-size: var(--t-m);
  }
  .botones {
    display: flex;
    align-items: flex-end;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: var(--esp-5) var(--esp-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .rejilla button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    text-align: left;
  }
  .rejilla button :global(.portada) {
    margin-bottom: var(--esp-2);
    transition: transform var(--medio) var(--curva);
  }
  .rejilla button:hover :global(.portada) {
    transform: translateY(-3px);
  }
  .rejilla button.elegido :global(.portada) {
    outline: 2px solid var(--tinte);
    outline-offset: 3px;
  }
  .nombre {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }
  .precio {
    color: var(--texto-2);
    font-size: var(--t-s);
    font-variant-numeric: tabular-nums;
  }
  .estrella {
    margin-left: 4px;
    color: #ffc35a;
  }
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
    .nuevo {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
