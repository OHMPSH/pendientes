<script lang="ts">
  import Mosaico from "../componentes/Mosaico.svelte";
  import Marca from "../componentes/Marca.svelte";
  import IconoModulo from "../componentes/IconoModulo.svelte";
  import Portada from "../componentes/Portada.svelte";
  import Icono from "../componentes/Icono.svelte";
  import * as api from "../lib/api";
  import { modulo, CATEGORIA, COLOR_CALENDARIO, type Modulo } from "../lib/navegacion";
  import { colorEstado, ETAPAS } from "../lib/estados";
  import { delDia, horario } from "../lib/calendario";
  import { racha, tocaEn } from "../lib/rutina";
  import { cuandoVence, diaLocal, dinero, horaDe, larga, saludo } from "../lib/texto";
  import type { Correo, Deseo, Evento, EstadoApp, Habito, Pendiente, Resumen } from "../lib/tipos";

  let { ir, alCambiar }: { ir: (m: Modulo, vista?: string) => void; alCambiar: () => void } = $props();

  const hoy = diaLocal();
  let pendientes: Pendiente[] = $state([]);
  let eventos: Evento[] = $state([]);
  let habitos: Habito[] = $state([]);
  let correos: Correo[] = $state([]);
  let deseos: Deseo[] = $state([]);
  let resumen: Resumen | null = $state(null);

  let proximos: Pendiente[] = $state([]);
  /** Todos los pendientes abiertos, tengan fecha o no. */
  let abiertos = $state(0);
  let estado: EstadoApp | null = $state(null);

  // Sin config.toml o sin base no hay nada que pedir: se muestra el aviso.
  api.estadoApp().then((e) => {
    estado = e;
    if (e.listo) cargar();
  });

  function cargar() {
    api.pendientes().then((p) => {
      abiertos = p.filter((x) => !x.hecho).length;
      const conFecha = p.filter((x) => !x.hecho && x.limite).sort((a, b) => a.limite!.localeCompare(b.limite!));
      pendientes = conFecha.filter((x) => x.limite! <= hoy);
      proximos = conFecha.filter((x) => x.limite! > hoy).slice(0, 5);
    });
    api.eventos().then((e) => (eventos = delDia(e, hoy)));
    api.habitos().then((h) => (habitos = h.filter((x) => tocaEn(x, new Date()))));
    api.correos().then((c) => (correos = c.filter((x) => x.importante && !x.atendido && x.categoria !== "postulacion").slice(0, 4)));
    api.deseos().then((d) => (deseos = d.filter((x) => !x.cumplido).sort((a, b) => b.prioridad - a.prioridad).slice(0, 6)));
    api.resumen().then((r) => (resumen = r));
  }

  const hechos = $derived(habitos.filter((h) => h.hechos.includes(hoy)).length);
  const pagos = $derived(correos.filter((c) => c.categoria === "pago").length);
  const ahora = Date.now();
  // El evento en curso o el siguiente, para destacarlo.
  const siguiente = $derived(eventos.find((e) => !e.todoElDia && new Date(e.fin).getTime() > ahora)?.id);

  const frase = $derived.by(() => {
    const partes = [`${pendientes.length} pendientes para hoy`];
    if (pagos) partes.push(`${pagos} ${pagos === 1 ? "pago" : "pagos"} por vencer`);
    partes.push(`${eventos.length} ${eventos.length === 1 ? "evento" : "eventos"} en tu agenda`);
    return `Tienes ${partes.slice(0, -1).join(", ")} y ${partes.at(-1)}.`;
  });

  async function completar(p: Pendiente) {
    await api.guardarPendiente({ ...p, hecho: true });
    pendientes = pendientes.filter((x) => x.id !== p.id);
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
      color: colorEstado(e.estados[0]),
    })),
  );
  const maximo = $derived(Math.max(1, ...etapas.map((e) => e.total)));
  const principal = (c: Correo) => c.datos[0]?.valor ?? "";
</script>

<div class="pagina">
  <header class="saludo">
    <p class="fecha">{larga(new Date())}</p>
    <h1>{saludo()}{resumen ? `, ${resumen.nombre}` : ""}</h1>
    <p class="frase">{frase}</p>
  </header>

  {#if estado && !estado.listo}
    <section class="tarjeta sin-config" role="alert">
      <h2>Falta configurar Pendientes</h2>
      <p>Corre <code>motor login</code> y luego vuelve a abrir Pendientes.</p>
      <p class="detalle-error">{estado.error}</p>
    </section>
  {:else}
  <div class="rejilla">
      <Mosaico def={modulo("pendientes")} titulo="Para hoy" abrir={() => ir("pendientes", "hoy")} clase="pend">
        {#if pendientes.length === 0}
          <p class="vacio">
            {#if abiertos === 0}
              Terminaste todo lo de hoy.
            {:else}
              Nada con fecha para hoy. Tienes {abiertos} {abiertos === 1 ? "pendiente abierto" : "pendientes abiertos"}.
            {/if}
          </p>
        {:else}
          <ul class="filas">
            {#each pendientes as p (p.id)}
              {@const c = cuandoVence(p.limite!)}
              <li>
                <Marca hecho={false} etiqueta="Marcar «{p.titulo}» como hecho" alCambiar={() => completar(p)} />
                <div class="cuerpo">
                  <span class="titulo">{p.titulo}</span>
                  {#if p.detalle}<span class="detalle">{p.detalle}</span>{/if}
                </div>
                <span class="cuando" class:tarde={c.tarde && c.texto !== "Hoy"}>{c.texto}</span>
              </li>
            {/each}
          </ul>
        {/if}
        {#if proximos.length}
          <h3>En los próximos días</h3>
          <ul class="filas">
            {#each proximos as p (p.id)}
              <li>
                <Marca hecho={false} etiqueta="Marcar «{p.titulo}» como hecho" alCambiar={() => completar(p)} />
                <div class="cuerpo">
                  <span class="titulo">{p.titulo}</span>
                  {#if p.detalle}<span class="detalle">{p.detalle}</span>{/if}
                </div>
                <span class="cuando">{cuandoVence(p.limite!).texto}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </Mosaico>
  
      <Mosaico def={modulo("calendario")} titulo="Agenda" abrir={() => ir("calendario")} clase="agenda">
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
                  {#if viene || e.lugar}
                    <span class="detalle">{[viene ? horario(e, hoy) : "", e.lugar].filter(Boolean).join(", ")}</span>
                  {/if}
                </div>
              </li>
            {/each}
          </ol>
        {/if}
      </Mosaico>
  
      <Mosaico def={modulo("rutina")} titulo="Rutina" abrir={() => ir("rutina")} clase="rutina">
        <p class="avance"><strong>{hechos}</strong> de {habitos.length} hábitos de hoy</p>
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
      </Mosaico>
  
      <Mosaico def={modulo("correo")} titulo="Correo importante" abrir={() => ir("correo", "importante")} clase="correo">
        {#if correos.length === 0}
          <p class="vacio">Nada importante por atender.</p>
        {:else}
          <ul class="filas">
            {#each correos as c (c.id)}
              {@const cat = CATEGORIA[c.categoria]}
              <li>
                <IconoModulo icono={cat.icono} tam={30} />
                <div class="cuerpo">
                  <span class="titulo">{c.remitente}</span>
                  <span class="detalle">{c.asunto}</span>
                </div>
                <div class="dato">
                  <span class="valor">{principal(c)}</span>
                  {#if c.limite}{@const v = cuandoVence(c.limite)}<span class="cuando" class:tarde={v.tarde}>{v.texto}</span>{/if}
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      </Mosaico>
  
      <Mosaico def={modulo("postulaciones")} titulo="Postulaciones" abrir={() => ir("postulaciones", "resumen")} clase="post">
        <ol class="etapas">
          {#each etapas as e (e.nombre)}
            <li style:--c={e.color}>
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
        {#if resumen?.porRevisar}
          <button class="aviso" onclick={() => ir("postulaciones", "revisar")}>
            <Icono nombre="revisar" tam={18} />
            {resumen.porRevisar} correos de postulaciones esperan que elijas su vacante
          </button>
        {/if}
      </Mosaico>
  
      <Mosaico def={modulo("deseos")} titulo="Lo que quieres" abrir={() => ir("deseos")} clase="deseos">
        <ul class="portadas">
          {#each deseos as d (d.id)}
            <li>
              <Portada titulo={d.nombre} icono={d.tipo === "comprar" ? "pago" : d.tipo} />
              <span class="detalle">{d.precio ? dinero(d.precio) : "Sin precio"}</span>
            </li>
          {/each}
        </ul>
      </Mosaico>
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
    padding: var(--esp-7) var(--esp-6) var(--esp-7);
  }
  .saludo {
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
    font-weight: 700;
    letter-spacing: -0.025em;
  }
  .frase {
    max-width: 72ch;
    color: var(--texto-2);
    font-size: var(--t-l);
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
    font-weight: 700;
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
    font-weight: 700;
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
  .portadas {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: var(--esp-4);
  }
  .portadas li {
    display: flex;
    flex-direction: column;
    gap: var(--esp-2);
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
    .portadas {
      grid-template-columns: repeat(4, 1fr);
    }
    .portadas li:nth-child(n + 5) {
      display: none;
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
