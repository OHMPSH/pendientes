<script lang="ts">
  import Boton from "../componentes/Boton.svelte";
  import Fallas from "../componentes/Fallas.svelte";
  import ResumenDia from "../componentes/ResumenDia.svelte";
  import Mosaico from "../componentes/Mosaico.svelte";
  import Marca from "../componentes/Marca.svelte";
  import IconoModulo from "../componentes/IconoModulo.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import Icono from "../componentes/Icono.svelte";
  import * as api from "../lib/api";
  import { Carga } from "../lib/carga.svelte";
  import { modulo, CATEGORIA, COLOR_CALENDARIO, type Ir } from "../lib/navegacion";
  import { colorEstado, ETAPAS } from "../lib/estados";
  import { agenda, type Cita } from "../lib/agenda";
  import { delDia, horario } from "../lib/calendario";
  import { racha, tocaEn } from "../lib/rutina";
  import { cuandoVence, cuantos, diaLocal, dinero, horaDe, larga, saludo, separarRemitente } from "../lib/texto";
  import type { Correo, Deseo, EstadoApp, Falla, Habito, Pendiente, Resumen, Vacante } from "../lib/tipos";

  let { ir, conRaspberry, alCambiar }: { ir: Ir; conRaspberry: boolean; alCambiar: () => void } = $props();

  const hoy = diaLocal();
  let vencidos: Pendiente[] = $state([]);
  let deHoy: Pendiente[] = $state([]);
  let eventos: Cita[] = $state([]);
  let habitos: Habito[] = $state([]);
  let correos: Correo[] = $state([]);
  let deseos: Deseo[] = $state([]);
  let resumen: Resumen | null = $state(null);
  let pagan: Vacante[] = $state([]);

  let proximos: Pendiente[] = $state([]);
  /** Todos los pendientes abiertos, tengan fecha o no. */
  let abiertos = $state(0);
  let estado: EstadoApp | null = $state(null);

  // Sin config.toml o sin base no hay nada que pedir: se muestra el aviso. Mientras se
  // sabe, cada tarjeta espera en su propia carga.
  let lectura: Promise<boolean> | null = null;
  function listo() {
    lectura ??= api.estadoApp().then(
      (e) => {
        estado = e;
        return e.listo;
      },
      (error) => {
        // Si falla no se guarda: «Reintentar» vuelve a preguntar.
        lectura = null;
        throw error;
      },
    );
    return lectura;
  }
  /** Una carga por tarjeta: cada una aparece en cuanto está lista y falla por separado. */
  const cargar = <T,>(leer: () => Promise<T>, usar: (datos: T) => void) =>
    new Carga(async () => {
      if (await listo()) usar(await leer());
    });

  const cPendientes = cargar(api.pendientes, (p) => {
    abiertos = p.filter((x) => !x.hecho).length;
    const conFecha = p.filter((x) => !x.hecho && x.limite).sort((a, b) => a.limite!.localeCompare(b.limite!));
    vencidos = conFecha.filter((x) => x.limite! < hoy);
    deHoy = conFecha.filter((x) => x.limite === hoy);
    proximos = conFecha.filter((x) => x.limite! > hoy).slice(0, 5);
  });
  const cEventos = cargar(agenda, (e) => (eventos = delDia(e, hoy).filter((x) => x.calendario !== "pendientes")));
  let fallas: Falla[] = $state([]);
  const cFallas = cargar(api.fallasRaspberry, (f) => (fallas = f));
  function vistas() {
    cFallas.leer();
    alCambiar();
  }
  const cHabitos = cargar(api.habitos, (h) => (habitos = h.filter((x) => tocaEn(x, new Date()))));
  const cCorreos = cargar(api.correos, (c) => {
    correos = c.filter((x) => x.importante && !x.atendido && x.categoria !== "postulacion").slice(0, 4);
  });
  const cDeseos = cargar(api.deseos, (d) => {
    deseos = d
      .filter((x) => !x.cumplido)
      .sort((a, b) => b.prioridad - a.prioridad)
      .slice(0, 6);
  });
  const cResumen = cargar(
    async () => {
      const r = await api.resumen();
      return { r, v: r.conTrabajo ? await api.vacantes() : [] };
    },
    ({ r, v }) => {
      resumen = r;
      pagan = v.filter((x) => x.activa).sort((a, b) => b.actualizado.localeCompare(a.actualizado));
    },
  );
  // Con trabajo, Postulaciones baja al final y solo muestra las que pagan más.
  const conTrabajo = $derived((resumen as Resumen | null)?.conTrabajo ?? false);

  const hechos = $derived(habitos.filter((h) => h.hechos.includes(hoy)).length);
  const ahora = Date.now();
  // El evento en curso o el siguiente, para destacarlo.
  const siguiente = $derived(eventos.find((e) => !e.todoElDia && new Date(e.fin).getTime() > ahora)?.id);

  async function completar(p: Pendiente) {
    await api.guardarPendiente({ ...p, hecho: true });
    vencidos = vencidos.filter((x) => x.id !== p.id);
    deHoy = deHoy.filter((x) => x.id !== p.id);
    proximos = proximos.filter((x) => x.id !== p.id);
    abiertos -= 1;
    alCambiar();
  }
  async function marcar(h: Habito) {
    const nuevo = await api.marcarHabito(h.id, hoy);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
  }
  const etapas = $derived(
    ETAPAS.map((e) => ({
      nombre: e.nombre,
      total: e.estados.reduce((s, x) => s + (resumen?.porEstado[x] ?? 0), 0),
    })),
  );
  const maximo = $derived(Math.max(1, ...etapas.map((e) => e.total)));
  const principal = (c: Correo) => c.datos[0]?.valor ?? "";
</script>

{#snippet grupo(nombre: string, lista: Pendiente[])}
  {#if lista.length}
    <h3 class:tarde={nombre === "Vencidos"}>{nombre}</h3>
    <ul class="filas">
      {#each lista as p (p.id)}
        {@const v = cuandoVence(p.limite!)}
        <li>
          <Marca hecho={false} etiqueta="Marcar «{p.titulo}» como hecho" alCambiar={() => completar(p)} />
          <div class="cuerpo">
            <span class="titulo">{p.titulo}</span>
            {#if p.detalle}<span class="detalle">{p.detalle}</span>{/if}
          </div>
          {#if nombre !== "Hoy"}<span class="cuando" class:tarde={v.tarde}>{v.texto}</span>{/if}
          {#if p.correo}
            {@const correo = p.correo}
            <!-- El error ya se muestra en la franja de aviso. -->
            <button class="gmail" title="Abrir en Gmail" aria-label="Abrir en Gmail: {p.titulo}" onclick={() => api.abrirCorreo(correo).catch(() => {})}>
              <Icono nombre="correo" tam={18} />
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

{#snippet porRevisar()}
  {#if resumen?.porRevisar}
    <button class="aviso" onclick={() => ir("postulaciones", "revisar")}>
      <Icono nombre="revisar" tam={18} />
      {resumen.porRevisar === 1
        ? "1 correo de postulaciones espera que elijas su vacante"
        : `${resumen.porRevisar} correos de postulaciones esperan que elijas su vacante`}
    </button>
  {/if}
{/snippet}

<div class="pagina">
  <header class="saludo">
    <div>
      <p class="fecha">{larga(new Date())}</p>
      <h1>{saludo()}{resumen ? `, ${resumen.nombre}` : ""}</h1>
    </div>
    {#if conRaspberry}
      <!-- El error ya se muestra en la franja de aviso. -->
      <Boton icono="abrir" titulo="Se abre en el navegador" onclick={() => api.abrirDashboard().catch(() => {})}>Dashboard de la Raspberry</Boton>
    {/if}
  </header>

  {#if estado && !estado.listo}
    <section class="tarjeta sin-config" role="alert">
      <h2>Falta configurar Pendientes</h2>
      <p>Corre <code>motor login</code> y luego vuelve a abrir Pendientes.</p>
      <p class="detalle-error">{estado.error}</p>
    </section>
  {:else}
  <Fallas {fallas} ver={() => ir("raspberry")} alVer={vistas} />
  <ResumenDia {ir} />
  <div class="rejilla" class:con-trabajo={conTrabajo}>
    <Mosaico def={modulo("pendientes")} titulo="Pendientes" abrir={() => ir("pendientes", "hoy")} clase="pend">
      <Cargando carga={cPendientes} filas={6} alto={46}>
        {#if vencidos.length + deHoy.length === 0}
          <p class="vacio">
            {#if abiertos === 0}
              Terminaste todo lo de hoy.
            {:else}
              Nada con fecha para hoy. Tienes {cuantos(abiertos, "pendiente abierto", "pendientes abiertos")}.
            {/if}
          </p>
        {/if}
        {@render grupo("Vencidos", vencidos)}
        {@render grupo("Hoy", deHoy)}
        {@render grupo("En los próximos días", proximos)}
      </Cargando>
    </Mosaico>

    <Mosaico def={modulo("calendario")} titulo="Agenda" abrir={() => ir("calendario")} clase="agenda">
      <Cargando carga={cEventos} filas={3} alto={38}>
        {#if eventos.length === 0}
          <p class="vacio">Sin eventos hoy.</p>
        {:else}
          <ol class="agenda-lista">
            {#each eventos as e (e.id)}
              {@const viene = !e.todoElDia && e.inicio.slice(0, 10) < hoy}
              <li class:siguiente={e.id === siguiente} style:--c={COLOR_CALENDARIO[e.calendario]}>
                <span class="hora">{e.todoElDia ? "Todo el día" : viene ? "En curso" : horaDe(e.inicio)}</span>
                <div class="cuerpo">
                  <span class="titulo">{e.titulo}</span>
                  {#if viene || e.lugar || e.nota}
                    <span class="detalle">{[viene ? horario(e, hoy) : "", e.lugar, e.nota].filter(Boolean).join(", ")}</span>
                  {/if}
                </div>
              </li>
            {/each}
          </ol>
        {/if}
      </Cargando>
    </Mosaico>

    <Mosaico def={modulo("rutina")} titulo="Rutina" abrir={() => ir("rutina")} clase="rutina">
      <Cargando carga={cHabitos} filas={3} alto={36}>
        {#if habitos.length === 0}
          <p class="vacio">Hoy no toca ningún hábito.</p>
        {:else}
          <p class="avance"><strong>{hechos}</strong> de {cuantos(habitos.length, "hábito", "hábitos")} de hoy</p>
          <ul class="habitos">
            {#each habitos as h (h.id)}
              {@const listo = h.hechos.includes(hoy)}
              <li>
                <Marca hecho={listo} etiqueta="{h.nombre}: {listo ? 'desmarcar' : 'marcar como hecho'}" tam={24} alCambiar={() => marcar(h)} />
                <span class="titulo" class:listo>{h.nombre}</span>
                <span class="racha" title="Racha de días">
                  <Icono nombre="llama" tam={14} />{racha(h)}
                </span>
              </li>
            {/each}
          </ul>
        {/if}
      </Cargando>
    </Mosaico>

    <Mosaico def={modulo("correo")} titulo="Correo importante" abrir={() => ir("correo", "importante")} clase="correo">
      <Cargando carga={cCorreos} filas={4} alto={46}>
        {#if correos.length === 0}
          <p class="vacio">Nada importante por atender.</p>
        {:else}
          <ul class="filas">
            {#each correos as c (c.id)}
              {@const cat = CATEGORIA[c.categoria]}
              <li>
                <button class="fila" onclick={() => ir("correo", "importante", { correo: c.id })}>
                  <IconoModulo icono={cat.icono} tam={30} />
                  <div class="cuerpo">
                    <span class="titulo">{separarRemitente(c.remitente).nombre}</span>
                    <span class="detalle">{c.asunto}</span>
                  </div>
                  <div class="dato">
                    <span class="valor">{principal(c)}</span>
                    {#if c.limite}{@const v = cuandoVence(c.limite)}<span class="cuando" class:tarde={v.tarde}>{v.texto}</span>{/if}
                  </div>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </Cargando>
    </Mosaico>

    {#if !conTrabajo}
      <Mosaico def={modulo("postulaciones")} titulo="Postulaciones" abrir={() => ir("postulaciones", "resumen")} clase="post">
        <Cargando carga={cResumen} filas={4} alto={44}>
          <ol class="etapas">
            {#each etapas as e (e.nombre)}
              <li>
                <span class="numero">{e.total}</span>
                <span class="detalle">{e.nombre}</span>
                <span class="barra" style:--p={e.total / maximo}></span>
              </li>
            {/each}
          </ol>
          {#if resumen}
            <ul class="recientes">
              {#each resumen.recientes.slice(0, 3) as r, i (i)}
                <li>
                  <span class="titulo">{r.vacante}</span>
                  <span class="estado" style:--c={colorEstado(r.nuevo)}>{r.nuevo}</span>
                </li>
              {/each}
            </ul>
          {/if}
          {@render porRevisar()}
        </Cargando>
      </Mosaico>
    {/if}

    <Mosaico def={modulo("deseos")} titulo="Deseos" abrir={() => ir("deseos")} clase="deseos">
      <Cargando carga={cDeseos} filas={3} alto={36} columnas="repeat(3, 1fr)">
        {#if deseos.length === 0}
          <p class="vacio">Todavía no hay deseos en tu lista.</p>
        {:else}
          <ul class="deseos-lista">
            {#each deseos as d (d.id)}
              <li>
                <span class="tipo"><Icono nombre={d.tipo === "comprar" ? "pago" : d.tipo} tam={18} /></span>
                <span class="titulo" title={d.nombre}>{d.nombre}</span>
                <span class="precio">{d.precio ? dinero(d.precio) : "Sin precio"}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </Cargando>
    </Mosaico>

    {#if conTrabajo}
      <Mosaico def={modulo("postulaciones")} titulo="Postulaciones que pagan más" abrir={() => ir("postulaciones", "activas")} clase="deseos">
        <Cargando carga={cResumen} filas={3} alto={46}>
          {#if pagan.length === 0}
            <p class="vacio">Ninguna de tus postulaciones activas dice pagar más que tu monto de Ajustes.</p>
          {:else}
            <ul class="filas">
              {#each pagan.slice(0, 3) as v (v.id)}
                <li>
                  <div class="cuerpo">
                    <span class="titulo">{v.puesto}</span>
                    <span class="detalle">{v.empresa}</span>
                  </div>
                  <span class="cuando">{v.sueldo}</span>
                </li>
              {/each}
            </ul>
            {#if pagan.length > 3}<p class="nota">Hay {pagan.length - 3} más en Postulaciones.</p>{/if}
          {/if}
          {@render porRevisar()}
        </Cargando>
      </Mosaico>
    {/if}
  </div>
  {/if}
</div>

<style>
  .sin-config {
    display: flex;
    flex-direction: column;
    gap: var(--esp-2);
    max-width: 640px;
    padding: var(--esp-5);
  }
  .sin-config h2 {
    font-size: var(--t-l);
  }
  .sin-config code {
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--grafito);
    font-size: var(--t-s);
  }
  .detalle-error {
    color: var(--texto-2);
    font-size: var(--t-s);
    overflow-wrap: anywhere;
  }
  .pagina {
    max-width: 1320px;
    margin: 0 auto;
    padding: var(--esp-4) var(--esp-6) var(--esp-7);
  }
  .saludo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-3);
    margin-bottom: var(--esp-6);
  }
  .fecha {
    color: var(--tinte);
    font-weight: 600;
  }
  h1 {
    margin: var(--esp-1) 0 var(--esp-2);
    font-family: var(--letra-display);
    font-size: var(--t-3xl);
    font-weight: 600;
    letter-spacing: -0.025em;
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(12, 1fr);
    gap: var(--esp-4);
  }
  .rejilla :global(.pend) {
    grid-column: span 7;
    grid-row: span 2;
  }
  .rejilla :global(.agenda),
  .rejilla :global(.rutina),
  .rejilla :global(.correo) {
    grid-column: span 5;
  }
  .rejilla :global(.post) {
    grid-column: span 7;
  }
  .rejilla :global(.deseos) {
    grid-column: span 12;
  }
  .con-trabajo :global(.correo) {
    grid-column: span 12;
  }
  .nota {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .filas li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 54px;
    border-top: 1px solid var(--borde);
  }
  .filas li:has(.fila) {
    border-top: 0;
  }
  /* Todo el renglón abre el correo; el fondo sobresale para que el texto siga alineado. */
  .fila {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    width: calc(100% + 2 * var(--esp-2));
    min-height: 54px;
    margin: 0 calc(-1 * var(--esp-2));
    padding: 0 var(--esp-2);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    text-align: left;
  }
  .fila:hover {
    background: var(--superficie-2);
  }
  .filas li:first-child {
    border-top: 0;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .titulo,
  .detalle {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .titulo {
    font-weight: 500;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .gmail {
    display: grid;
    flex: none;
    place-items: center;
    width: 36px;
    height: 36px;
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    color: var(--texto-2);
  }
  .gmail:hover {
    background: var(--superficie-2);
    color: var(--acento-claro);
  }
  .cuando {
    flex: none;
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  .cuando.tarde {
    color: var(--peligro);
    font-weight: 600;
  }
  h3 {
    margin: var(--esp-4) 0 var(--esp-1);
    color: var(--texto-3);
    font-size: var(--t-s);
    font-weight: 600;
  }
  h3:first-child {
    margin-top: 0;
  }
  h3.tarde {
    color: var(--peligro);
  }
  .vacio {
    padding: var(--esp-3) 0;
    color: var(--texto-2);
  }
  .dato {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    flex: none;
  }
  .valor {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  /* Agenda: cada evento con un punto del color de su calendario; el siguiente resalta en naranja. */
  .agenda-lista li {
    position: relative;
    display: flex;
    gap: var(--esp-3);
    padding: var(--esp-2) var(--esp-3) var(--esp-2) calc(var(--esp-3) + 14px);
    margin-bottom: var(--esp-1);
    border: 1px solid transparent;
    border-radius: var(--radio-control);
    color: var(--texto-2);
  }
  .agenda-lista li::before {
    content: "";
    position: absolute;
    top: calc(var(--esp-2) + 7px);
    left: var(--esp-3);
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--c);
  }
  .agenda-lista li.siguiente {
    border-color: var(--acento-borde);
    background: var(--acento-fondo);
    color: var(--texto);
  }
  .hora {
    flex: none;
    width: 72px;
    white-space: nowrap;
    color: var(--texto-2);
    font-size: var(--t-s);
    font-variant-numeric: tabular-nums;
  }
  .avance {
    margin-bottom: var(--esp-2);
    color: var(--texto-2);
  }
  .avance strong {
    color: var(--texto);
    font-size: var(--t-xl);
  }
  .habitos {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--esp-2) var(--esp-4);
  }
  .habitos li {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    min-width: 0;
    min-height: 36px;
  }
  .habitos .titulo {
    flex: 1;
    font-size: var(--t-s);
    transition: color var(--medio) var(--curva);
  }
  .habitos .listo {
    color: var(--texto-3);
  }
  .racha {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    color: var(--texto-2);
    font-size: var(--t-xs);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .etapas {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: var(--esp-4);
  }
  .etapas li {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .numero {
    color: var(--texto);
    letter-spacing: -0.03em;
    font-family: var(--letra-display);
    font-size: var(--t-2xl);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    line-height: 1.1;
  }
  .barra {
    height: 4px;
    margin-top: var(--esp-2);
    border-radius: 2px;
    background: linear-gradient(90deg, var(--acento) calc(var(--p) * 100%), var(--grafito) 0);
  }
  .recientes {
    margin-top: var(--esp-4);
  }
  .recientes li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-3);
    min-height: 34px;
    border-top: 1px solid var(--borde);
    font-size: var(--t-s);
  }
  .estado {
    flex: none;
    color: var(--c);
    font-weight: 600;
  }
  .aviso {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    margin-top: var(--esp-4);
    padding: var(--esp-3);
    border: 1px solid var(--borde-fuerte);
    border-radius: var(--radio-control);
    background: var(--tarjeta-2);
    color: var(--texto);
    text-align: left;
  }
  .aviso:hover {
    border-color: var(--acento-borde);
    background: var(--acento-fondo);
  }
  .deseos-lista {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--esp-2) var(--esp-6);
  }
  .deseos-lista li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 36px;
  }
  .deseos-lista .titulo {
    flex: 1;
  }
  .tipo {
    display: inline-flex;
    color: var(--texto-2);
  }
  .precio {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  @media (max-width: 1200px) {
    .rejilla :global(.pend),
    .rejilla :global(.post) {
      grid-column: span 12;
      grid-row: auto;
    }
    .rejilla :global(.agenda),
    .rejilla :global(.rutina),
    .rejilla :global(.correo) {
      grid-column: span 6;
    }
    .rejilla :global(.correo) {
      grid-column: span 12;
    }
    .deseos-lista {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @media (max-width: 900px) {
    .pagina {
      padding: var(--esp-5);
    }
    .rejilla :global(.agenda),
    .rejilla :global(.rutina) {
      grid-column: span 12;
    }
  }
</style>
