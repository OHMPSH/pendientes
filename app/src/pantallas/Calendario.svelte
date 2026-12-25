<script lang="ts">
  import { untrack } from "svelte";
  import Boton from "../componentes/Boton.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import { Carga } from "../lib/carga.svelte";
  import * as api from "../lib/api";
  import { COLOR_CALENDARIO, type Ir } from "../lib/navegacion";
  import { agenda, sinFecha, type Cita } from "../lib/agenda";
  import type { Pendiente } from "../lib/tipos";
  import { cuando, delDia, horario } from "../lib/calendario";
  import { cuandoVence, cuantos, diaLocal } from "../lib/texto";

  let { vista, ir, dia = null }: { vista: string; ir: Ir; dia?: string | null } = $props();

  let eventos: Cita[] = $state([]);
  let sueltos: Pendiente[] = $state([]);
  const MAX_SUELTOS = 6;
  const carga = new Carga(async () => {
    [eventos, sueltos] = await Promise.all([agenda(), sinFecha()]);
  });

  const hoy = diaLocal();
  // Desde el resumen se abre en el día de esa cita.
  let elegido = $state(untrack(() => dia) ?? hoy);
  let mes = $state(untrack(() => new Date(Number(elegido.slice(0, 4)), Number(elegido.slice(5, 7)) - 1, 1)));

  const visibles = $derived(eventos.filter((e) => vista === "todos" || e.calendario === vista));
  const titulo = $derived(
    new Intl.DateTimeFormat("es-MX", { month: "long", year: "numeric" }).format(mes).replace(/^./, (c) => c.toUpperCase()),
  );
  const SEMANA = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];

  /** 6 semanas que empiezan en lunes y contienen el mes. */
  const dias = $derived.by(() => {
    const inicio = new Date(mes);
    inicio.setDate(1 - ((mes.getDay() + 6) % 7));
    return Array.from({ length: 42 }, (_, i) => {
      const d = new Date(inicio);
      d.setDate(inicio.getDate() + i);
      const dia = diaLocal(d);
      return {
        dia,
        numero: d.getDate(),
        delMes: d.getMonth() === mes.getMonth(),
        eventos: delDia(visibles, dia),
      };
    });
  });
  const delElegido = $derived(delDia(visibles, elegido));
  const ahora = Date.now();
  const proximos = $derived(visibles.filter((e) => new Date(e.fin).getTime() > ahora).slice(0, 6));
  const cuandoEs = (e: Cita) => (e.nota ? `${cuandoVence(e.inicio.slice(0, 10)).texto}, ${e.nota}` : cuando(e));
  const ENLACE = { presupuesto: "Ver en Presupuesto", pendientes: "Ver en Pendientes", correo: "Ver el correo" } as Record<string, string>;
  const nombreDia = $derived(
    new Intl.DateTimeFormat("es-MX", { weekday: "long", day: "numeric", month: "long" })
      .format(new Date(`${elegido}T12:00:00`))
      .replace(/^./, (c) => c.toUpperCase()),
  );

  function mover(n: number) {
    mes = new Date(mes.getFullYear(), mes.getMonth() + n, 1);
  }
  function irHoy() {
    mes = new Date(new Date().getFullYear(), new Date().getMonth(), 1);
    elegido = hoy;
  }
</script>

<div class="contenedor">
  <section class="mes">
    <header>
      <h1>{titulo}</h1>
      <div class="nav">
        <Boton tipo="sutil" onclick={irHoy}>Hoy</Boton>
        <Boton icono="izquierda" titulo="Mes anterior" onclick={() => mover(-1)} />
        <Boton icono="derecha" titulo="Mes siguiente" onclick={() => mover(1)} />
      </div>
    </header>

    <div class="rejilla tarjeta" role="grid" aria-label={titulo}>
      {#each SEMANA as s (s)}<span class="cabeza" role="columnheader">{s}</span>{/each}
      {#each dias as d (d.dia)}
        <button
          class="dia"
          class:fuera={!d.delMes}
          class:hoy={d.dia === hoy}
          class:elegido={d.dia === elegido}
          role="gridcell"
          aria-selected={d.dia === elegido}
          aria-label="{d.numero}, {cuantos(d.eventos.length, 'asunto', 'asuntos')}"
          onclick={() => (elegido = d.dia)}
        >
          <span class="numero">{d.numero}</span>
          {#each d.eventos.slice(0, 2) as e (e.id)}
            <span class="evento {e.calendario}" class:tarde={e.tarde} style:--c={COLOR_CALENDARIO[e.calendario]}>{e.titulo}</span>
          {/each}
          {#if d.eventos.length > 2}<span class="mas">{d.eventos.length - 2} más</span>{/if}
        </button>
      {/each}
    </div>
  </section>

  <aside>
    <h2>{nombreDia}</h2>
    <Cargando {carga} filas={4} alto={58}>
    {#if delElegido.length === 0}
      <p class="vacio">Día libre.</p>
    {:else}
      <ul>
        {#each delElegido as e (e.id)}
          <li class="tarjeta {e.calendario}" class:tarde={e.tarde} style:--c={COLOR_CALENDARIO[e.calendario]}>
            <span class="titulo">{e.titulo}</span>
            <span class="detalle">{e.nota ?? horario(e, elegido)}{e.lugar ? `, ${e.lugar}` : ""}{e.tarde ? ". Ya venció." : ""}</span>
            {#if e.abrir}
              {@const a = e.abrir}
              <button class="enlace" onclick={() => ir(a.modulo, a.vista, a.foco)}>{ENLACE[a.modulo]}</button>
            {:else if e.enlace}
              <button class="enlace" onclick={() => api.abrirEvento(e.enlace).catch(() => {})}>Ver en Google Calendar</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    <h2 class="segundo">Próximos</h2>
    <ul class="proximos">
      {#each proximos as e (e.id)}
        <li class={e.calendario} style:--c={COLOR_CALENDARIO[e.calendario]}>
          <span class="titulo">{e.titulo}</span>
          <span class="detalle">{cuandoEs(e)}</span>
        </li>
      {/each}
    </ul>
    {#if eventos.length === 0}
      <p class="vacio">Aún no hay nada con fecha. Aquí salen tus eventos de Google Calendar, tus pagos y tus pendientes.</p>
    {:else if proximos.length === 0}
      <p class="vacio">Nada próximo.</p>
    {/if}

    {#if sueltos.length && (vista === "todos" || vista === "pendientes")}
      <h2 class="segundo">Sin fecha</h2>
      <ul class="proximos">
        {#each sueltos.slice(0, MAX_SUELTOS) as p (p.id)}
          <li class="pendientes" style:--c={COLOR_CALENDARIO.pendientes}>
            <span class="titulo">{p.titulo}</span>
          </li>
        {/each}
      </ul>
      <button class="enlace sueltos" onclick={() => ir("pendientes", "todos")}>
        {sueltos.length > MAX_SUELTOS ? `Ver los ${sueltos.length} y ponerles fecha` : "Ponerles fecha"}
      </button>
    {/if}
    </Cargando>
  </aside>
</div>

<style>
  .contenedor {
    display: flex;
    height: 100%;
  }
  .mes {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    padding: var(--arriba) var(--esp-5) var(--esp-5) var(--esp-6);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--esp-4);
  }
  h1 {
    font-family: var(--letra-display);
    font-size: var(--t-2xl);
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  .nav {
    display: flex;
    gap: var(--esp-1);
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    grid-template-rows: auto repeat(6, 1fr);
    flex: 1;
    min-height: 480px;
    overflow: hidden;
  }
  .cabeza {
    padding: var(--esp-2) var(--esp-3);
    color: var(--texto-3);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .dia {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    padding: var(--esp-2);
    border: 0;
    border-top: 1px solid var(--borde);
    border-left: 1px solid var(--borde);
    background: none;
    text-align: left;
    transition: background var(--rapido) var(--curva);
  }
  .dia:nth-child(7n + 1) {
    border-left: 0;
  }
  .dia:hover {
    background: var(--superficie);
  }
  .dia.elegido {
    background: var(--superficie-2);
  }
  .fuera .numero {
    color: var(--texto-3);
    font-weight: 400;
  }
  .numero {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    font-size: var(--t-s);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .hoy .numero {
    background: var(--acento);
    color: var(--sobre-acento);
  }
  /* Evento en la cuadrícula: punto del color de su calendario y texto neutro. */
  .evento::before {
    content: "";
    display: inline-block;
    width: 6px;
    height: 6px;
    margin-right: 5px;
    border-radius: 50%;
    background: var(--c);
    vertical-align: 1px;
  }
  /* Además del color, la forma: pagos en cuadro, pendientes en anillo, eventos en punto. */
  .pagos::before {
    border-radius: 2px !important;
  }
  .pendientes::before {
    border: 2px solid var(--c);
    background: transparent !important;
  }
  .tarde {
    --c: var(--peligro) !important;
  }
  .evento {
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--superficie-2);
    font-size: var(--t-xs);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mas {
    padding-left: 6px;
    color: var(--texto-3);
    font-size: var(--t-xs);
  }
  aside {
    flex: none;
    width: 300px;
    padding: var(--arriba) var(--esp-5);
    overflow-y: auto;
    border-left: 1px solid var(--borde);
  }
  h2 {
    margin-bottom: var(--esp-3);
    font-size: var(--t-l);
  }
  .segundo {
    margin-top: var(--esp-6);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--esp-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    position: relative;
    display: flex;
    flex-direction: column;
    padding: var(--esp-3) var(--esp-3) var(--esp-3) calc(var(--esp-3) + 14px);
  }
  li::before {
    content: "";
    position: absolute;
    top: calc(var(--esp-3) + 6px);
    left: var(--esp-3);
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--c);
  }
  .proximos li {
    padding: var(--esp-1) var(--esp-3) var(--esp-1) calc(var(--esp-3) + 14px);
  }
  .proximos li::before {
    top: calc(var(--esp-1) + 6px);
  }
  .titulo {
    font-weight: 500;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .vacio {
    color: var(--texto-2);
  }
  .enlace {
    align-self: flex-start;
    margin-top: var(--esp-1);
    padding: 0;
    border: 0;
    background: none;
    color: var(--acento-claro);
    font-size: var(--t-s);
  }
  .sueltos {
    margin: var(--esp-2) 0 0 calc(var(--esp-3) + 14px);
    text-align: left;
  }
  .enlace:hover {
    text-decoration: underline;
  }
  /* Ventana angosta: el día elegido y los próximos van debajo del mes. */
  @media (max-width: 1150px) {
    .contenedor {
      flex-direction: column;
      overflow-y: auto;
    }
    .mes {
      flex: none;
    }
    /* Mes compacto, solo con puntos, para que el día elegido se vea sin desplazarse. */
    .rejilla {
      grid-template-rows: auto repeat(6, 54px);
      min-height: 0;
    }
    .dia {
      flex-flow: row wrap;
      align-content: flex-start;
      align-items: center;
    }
    .evento {
      padding: 0;
      background: none;
      font-size: 0;
    }
    .evento::before {
      margin: 0;
    }
    .mas {
      padding: 0;
    }
    aside {
      width: auto;
      padding: var(--esp-5);
      overflow: visible;
      border-top: 1px solid var(--borde);
      border-left: 0;
    }
    .mes {
      padding: var(--esp-5);
    }
  }
</style>
