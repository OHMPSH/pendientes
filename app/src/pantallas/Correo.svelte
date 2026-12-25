<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import IconoModulo from "../componentes/IconoModulo.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { CATEGORIA, modulo } from "../lib/navegacion";
  import { cuandoVence, cuantos, relativa, valorLegible, separarRemitente } from "../lib/texto";
  import type { Correo, Cuenta } from "../lib/tipos";

  let {
    vista,
    cuentas,
    inicial = null,
    alCambiar,
  }: { vista: string; cuentas: Cuenta[]; inicial?: number | null; alCambiar: () => void } = $props();

  let todos: Correo[] = $state([]);
  let elegidoId: number | null = $state(null);
  let verAtendidos = $state(false);
  let creando = $state(false);
  const carga = new Carga(async () => {
    todos = [...(await api.correos())];
    elegidoId ??= inicial;
  });

  const nombreVista = $derived(
    vista.startsWith("cuenta-")
      ? (cuentas.find((c) => `cuenta-${c.id}` === vista)?.nombre ?? "Cuenta")
      : (modulo("correo").vistas.find((v) => v.id === vista)?.nombre ?? ""),
  );
  const lista = $derived(
    todos
      .filter((c) =>
        vista === "importante"
          ? c.importante
          : vista.startsWith("cuenta-")
            ? `cuenta-${c.cuenta}` === vista
            : c.categoria === vista,
      )
      // El que está abierto no desaparece al atenderlo: se queda hasta abrir otro.
      .filter((c) => verAtendidos || !c.atendido || c.id === elegidoId)
      .sort((a, b) => b.fecha.localeCompare(a.fecha)),
  );
  const sinAtender = $derived(lista.filter((c) => !c.atendido).length);
  const elegido = $derived(lista.find((c) => c.id === elegidoId) ?? null);
  // Al cambiar de vista se abre el primero de la lista.
  $effect(() => {
    if (!elegido) elegidoId = lista[0]?.id ?? null;
  });
  // Lo que está abierto un momento cuenta como leído, también el que se abre solo.
  $effect(() => {
    if (!elegido || elegido.leido) return;
    const id = elegido.id;
    const t = setTimeout(() => leer(id), 800);
    return () => clearTimeout(t);
  });

  const cuenta = (id: number) => cuentas.find((c) => c.id === id);

  const cambiar = (id: number, datos: Partial<Correo>) => (todos = todos.map((x) => (x.id === id ? { ...x, ...datos } : x)));

  /** Deja el correo a la vista aquí y lo abre en Gmail. */
  async function abrir(id: number) {
    elegidoId = id;
    await api.abrirCorreo(id);
    cambiar(id, { leido: true });
    alCambiar();
  }

  async function leer(id: number) {
    await api.leerCorreo(id);
    cambiar(id, { leido: true });
    alCambiar();
  }
  async function atender(c: Correo) {
    await api.atenderCorreo(c.id, !c.atendido);
    cambiar(c.id, { atendido: !c.atendido, leido: true });
    mostrarAviso(c.atendido ? "El correo volvió a tu lista." : "Correo marcado como atendido.");
    alCambiar();
  }
  async function crearPendiente(c: Correo) {
    creando = true;
    try {
      const p = await api.pendienteDeCorreo(c.id);
      cambiar(c.id, { conPendiente: true, atendido: true, leido: true });
      mostrarAviso(`Pendiente creado en ${p.lista}${p.limite ? `, para ${cuandoVence(p.limite).texto.toLowerCase()}` : ""}.`);
      alCambiar();
    } finally {
      creando = false;
    }
  }
</script>

<div class="contenedor">
  <section class="lista">
    <Encabezado titulo={nombreVista} subtitulo={carga.estado !== "lista" ? "" : verAtendidos ? cuantos(lista.length, "correo", "correos") : `${sinAtender} sin atender`} />
    <label class="casilla">
      <input type="checkbox" bind:checked={verAtendidos} />
      Mostrar atendidos
    </label>
    <Cargando {carga} filas={7} alto={76}>
    {#if lista.length === 0}
      <p class="vacio">No hay correos aquí. Cuando llegue algo que reconozcan tus reglas aparecerá en esta lista.</p>
    {:else}
      <ul>
        {#each lista as c (c.id)}
          {@const cat = CATEGORIA[c.categoria]}
          <li>
            <button class="fila" class:activa={elegido?.id === c.id} class:atendido={c.atendido} title="Abrir en Gmail" onclick={() => abrir(c.id).catch(() => {})}>
              <IconoModulo icono={cat.icono} tam={38} />
              <div class="cuerpo">
                <div class="linea">
                  <span class="remitente">{separarRemitente(c.remitente).nombre}</span>
                  <span class="fecha">{relativa(c.fecha)}</span>
                </div>
                <span class="asunto">{c.asunto}</span>
                <div class="linea">
                  <span class="dato">{valorLegible(c.datos[0]?.valor ?? "")}</span>
                  {#if !c.leido}<span class="nuevo" aria-label="Sin leer"></span>{/if}
                </div>
              </div>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    </Cargando>
  </section>

  <article class="detalle">
    {#if elegido}
      {@const cat = CATEGORIA[elegido.categoria]}
      {@const cu = cuenta(elegido.cuenta)}
      {@const de = separarRemitente(elegido.remitente)}
      <header>
        <IconoModulo icono={cat.icono} tam={48} />
        <div>
          <span class="remitente">{de.nombre}</span>
          {#if de.direccion}<span class="meta">{de.direccion}</span>{/if}
          <span class="meta">
            {relativa(elegido.fecha)}, en
            <span class="cuenta" style:--c={cu?.color}>{cu?.nombre}</span>
          </span>
        </div>
      </header>
      <h2>{elegido.asunto}</h2>

      <dl class="datos">
        {#each elegido.datos as d (d.etiqueta)}
          <div class="tarjeta">
            <dt>{d.etiqueta}</dt>
            <dd>{valorLegible(d.valor)}</dd>
          </div>
        {/each}
      </dl>

      <p class="extracto">{elegido.extracto}</p>

      <div class="acciones">
        {#if elegido.conPendiente}
          <Boton icono="check" deshabilitado>Pendiente creado</Boton>
        {:else}
          <Boton tipo="principal" icono="pendientes" deshabilitado={creando} onclick={() => crearPendiente(elegido!)}>
            {creando ? "Creando…" : "Crear pendiente"}
          </Boton>
        {/if}
        <Boton icono="abrir" onclick={() => abrir(elegido!.id).catch(() => {})}>Abrir en Gmail</Boton>
        <Boton icono="check" onclick={() => atender(elegido!)}>{elegido.atendido ? "Marcar como sin atender" : "Marcar como atendido"}</Boton>
      </div>
    {:else if carga.estado === "lista" && lista.length}
      <p class="vacio">Elige un correo para ver lo que encontró el motor.</p>
    {/if}
  </article>
</div>

<style>
  .contenedor {
    display: flex;
    height: 100%;
  }
  .lista {
    display: flex;
    flex-direction: column;
    flex: none;
    width: 420px;
    padding: var(--arriba) var(--esp-4) var(--esp-4) var(--esp-5);
    overflow-y: auto;
    border-right: 1px solid var(--borde);
  }
  .casilla {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    margin: calc(-1 * var(--esp-3)) 0 var(--esp-3);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .casilla input {
    accent-color: var(--tinte);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--esp-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .fila {
    display: flex;
    gap: var(--esp-3);
    width: 100%;
    padding: var(--esp-3);
    border: 1px solid transparent;
    border-radius: var(--radio-panel);
    background: none;
    text-align: left;
    transition: background var(--rapido) var(--curva);
  }
  .fila:hover {
    background: var(--superficie);
  }
  .fila.activa {
    border-color: var(--borde);
    background: var(--superficie-2);
  }
  /* Lo atendido baja de peso sin perder contraste. */
  .fila.atendido .cuerpo * {
    color: var(--texto-2);
    font-weight: 400;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    gap: 1px;
  }
  .linea {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-2);
  }
  .remitente {
    font-weight: 600;
  }
  .fecha {
    flex: none;
    color: var(--texto-3);
    font-size: var(--t-xs);
  }
  .asunto {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .dato {
    color: var(--texto);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .nuevo {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--acento);
  }
  .detalle {
    flex: 1;
    min-width: 0;
    padding: var(--esp-4) var(--esp-6) var(--esp-7);
    overflow-y: auto;
  }
  .detalle header {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
  }
  .detalle header div {
    display: flex;
    flex-direction: column;
  }
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .cuenta {
    color: var(--c);
    font-weight: 600;
  }
  h2 {
    max-width: 30ch;
    margin: var(--esp-5) 0;
    font-family: var(--letra-display);
    font-size: var(--t-2xl);
    font-weight: 600;
    letter-spacing: -0.02em;
    overflow-wrap: anywhere;
  }
  .datos {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: var(--esp-3);
    margin: 0 0 var(--esp-5);
  }
  .datos div {
    padding: var(--esp-3) var(--esp-4);
  }
  dt {
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  dd {
    margin: 2px 0 0;
    font-size: var(--t-l);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .extracto {
    max-width: 65ch;
    color: var(--texto-2);
    line-height: 1.6;
  }
  .acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--esp-2);
    margin-top: var(--esp-5);
  }
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .lista {
      width: 340px;
    }
    .detalle {
      padding: var(--esp-5);
    }
  }
</style>
