<script lang="ts">
  import Boton from "./Boton.svelte";
  import DetallePunto from "./DetallePunto.svelte";
  import Icono from "./Icono.svelte";
  import * as api from "../lib/api";
  import type { NombreIcono } from "../lib/iconos";
  import type { Ir, Modulo } from "../lib/navegacion";
  import { horaDe } from "../lib/texto";
  import type { PuntoResumen, ResumenDia } from "../lib/tipos";

  /** Resumen del día: el motor lo hace a sus horas; si aún no hay, se hace al abrir la app. */
  let { ir }: { ir: Ir } = $props();

  let r: ResumenDia | null = $state(null);
  let haciendo = $state(true);
  // Solo se pregunta si hace falta invitar: comprobar la sesión abre el programa de Claude.
  let sinClaude = $state(false);
  $effect(() => {
    if (r && !r.conClaude && !r.nota) api.estadoClaude().then((e) => (sinClaude = e !== "conectado")).catch(() => {});
  });
  const titulo = $derived.by(() => {
    const hora = (r ? new Date(r.hecho) : new Date()).getHours();
    return `Resumen de tu ${hora < 12 ? "mañana" : hora < 19 ? "tarde" : "noche"}`;
  });
  // El motor pudo hacer uno nuevo con la ventana abierta.
  $effect(() => {
    const reloj = setInterval(releer, 60_000);
    return () => clearInterval(reloj);
  });

  const TIPOS: Record<PuntoResumen["tipo"], { icono: NombreIcono; ir: [Modulo, string]; nombre: string }> = {
    pago: { icono: "pago", ir: ["presupuesto", "resumen"], nombre: "Pago" },
    pendiente: { icono: "pendientes", ir: ["pendientes", "todos"], nombre: "Pendiente" },
    cita: { icono: "calendario", ir: ["calendario", "todos"], nombre: "Agenda" },
    correo: { icono: "correo", ir: ["correo", "importante"], nombre: "Correo" },
    postulacion: { icono: "postulaciones", ir: ["postulaciones", "resumen"], nombre: "Postulación" },
  };

  async function actualizar() {
    haciendo = true;
    try {
      r = await api.actualizarResumen();
    } catch {
      // El motivo ya se muestra en la franja de aviso; el resumen anterior se queda.
    } finally {
      haciendo = false;
    }
  }
  async function empezar() {
    try {
      r = await api.resumenDia();
    } catch {
      haciendo = false;
      return;
    }
    if (r) haciendo = false;
    else await actualizar();
  }
  empezar();

  /** Vuelve a leer el guardado: sin los correos que ya se abrieron. No llama a Claude. */
  async function releer() {
    if (haciendo || !r) return;
    const nuevo = await api.resumenDia().catch(() => null);
    if (nuevo && !haciendo) r = nuevo;
  }
  // Texto del punto desplegado; uno a la vez.
  let abierto: string | null = $state(null);
  const seDespliega = (p: PuntoResumen) => p.correos.length > 0 || !!p.pendiente || !!p.dia;
  function abrir(p: PuntoResumen) {
    if (seDespliega(p)) abierto = abierto === p.texto ? null : p.texto;
    else ir(...TIPOS[p.tipo].ir);
  }
  /** Abre ese correo en Gmail; al quedar leído, el punto se va. */
  async function abrirCorreo(id: number) {
    // El error ya se muestra en la franja de aviso.
    await api.abrirCorreo(id).catch(() => {});
    await releer();
  }
  /** Hace algo con cada correo del punto; al quedar leídos, el punto se va. */
  async function conCada(p: PuntoResumen, hacer: (id: number) => Promise<void>) {
    try {
      for (const id of p.correos) await hacer(id);
    } catch {
      // El motivo ya se muestra en la franja de aviso.
    }
    await releer();
  }
</script>

<svelte:window onfocus={releer} />

<section class="tarjeta" aria-label={titulo} aria-busy={haciendo}>
  <header>
    <h2>{titulo}</h2>
    <Boton icono="recargar" deshabilitado={haciendo} onclick={actualizar}>{haciendo && r ? "Actualizando…" : "Actualizar resumen"}</Boton>
  </header>

  {#if r}
    <div class="contenido" class:viejo={haciendo}>
      {#each r.explicacion.filter((x) => x.importante) as x, i (i)}
        <p class="frase importante"><strong>IMPORTANTE:</strong> {x.texto}</p>
      {/each}
      <p class="frase">{r.frase}</p>
      {#each r.explicacion.filter((x) => !x.importante) as x, i (i)}<p class="explicacion">{x.texto}</p>{/each}
      {#if r.puntos.length}
        <h3>Para revisar</h3>
        <ul>
          {#each r.puntos as p, i (i)}
            {@const t = TIPOS[p.tipo]}
            <li>
              <button class="punto" aria-expanded={seDespliega(p) ? abierto === p.texto : undefined} onclick={() => abrir(p)}>
                <span class="icono" title={t.nombre}><Icono nombre={t.icono} tam={18} /></span>
                <span>{#if p.urgente}<strong class="urgente">Urgente</strong>{/if}{p.texto}</span>
                {#if seDespliega(p)}<span class="icono flecha"><Icono nombre="derecha" tam={16} /></span>{/if}
              </button>
              {#if p.correos.length}
                <button class="visto" aria-label="Ya lo vi: {p.texto}" onclick={() => conCada(p, api.leerCorreo)}>
                  <Icono nombre="check" tam={16} />Ya lo vi
                </button>
              {/if}
              {#if abierto === p.texto}<DetallePunto {p} {ir} {abrirCorreo} />{/if}
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {:else if haciendo}
    <div class="espera" aria-hidden="true"><span></span><span></span><span></span></div>
  {:else}
    <p class="frase">Aún no hay resumen de hoy. Pulsa «Actualizar resumen» para hacerlo.</p>
  {/if}

  <p class="pie" role="status">
    {#if haciendo}
      Revisando tu correo y preparando el resumen. Puede tardar un par de minutos.
    {:else if r?.nota}
      {r.nota} Este resumen se hizo sin Claude, a las {horaDe(r.hecho)}
    {:else if r?.conClaude}
      Hecho con Claude a las {horaDe(r.hecho)}
    {:else if r}
      Hecho a las {horaDe(r.hecho)}
      {#if sinClaude}
        <button class="enlace" onclick={() => ir("ajustes")}>Conecta Claude para que también resuma tus correos</button>
      {/if}
    {/if}
  </p>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--esp-3);
    margin-bottom: var(--esp-4);
    padding: var(--esp-4) var(--esp-5) var(--esp-4);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-3);
  }
  h2 {
    font-size: var(--t-l);
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  .contenido {
    transition: opacity var(--medio) var(--curva);
  }
  .viejo {
    opacity: 0.5;
  }
  .frase {
    max-width: 72ch;
    font-size: var(--t-l);
    line-height: 1.45;
    text-wrap: pretty;
  }
  .importante {
    margin-bottom: var(--esp-3);
  }
  .importante strong {
    color: var(--acento-claro);
  }
  .explicacion {
    max-width: 80ch;
    margin-top: var(--esp-3);
    line-height: 1.5;
    text-wrap: pretty;
  }
  h3 {
    margin-top: var(--esp-5);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .urgente {
    margin-right: var(--esp-2);
    padding: 1px 8px;
    border: 1px solid var(--acento-borde);
    border-radius: var(--radio-chip);
    background: var(--acento-fondo);
    color: var(--acento-claro);
    font-size: var(--t-xs);
    font-weight: 600;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr));
    column-gap: var(--esp-5);
    margin: var(--esp-1) 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--esp-3);
  }
  .punto {
    display: flex;
    flex: 1;
    align-items: flex-start;
    gap: var(--esp-3);
    min-width: 0;
    min-height: 44px;
    margin: 0 calc(-1 * var(--esp-2));
    padding: 10px var(--esp-2);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    text-align: left;
    line-height: 1.45;
  }
  .punto:hover,
  .visto:hover {
    background: var(--superficie-2);
  }
  .visto {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--esp-1);
    min-height: 44px;
    padding: 0 var(--esp-2);
    border: 0;
    border-radius: var(--radio-control);
    background: none;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .visto:hover {
    color: var(--texto);
  }
  .icono {
    display: grid;
    flex: none;
    height: 1.45em;
    place-items: center;
    color: var(--texto-2);
  }
  .flecha {
    transition: transform var(--rapido) var(--curva);
  }
  .punto[aria-expanded="true"] .flecha {
    transform: rotate(90deg);
  }
  .pie {
    min-height: 1.45em;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .enlace {
    padding: 0;
    border: 0;
    background: none;
    color: var(--acento-claro);
    font-size: inherit;
    text-align: left;
  }
  .enlace:hover {
    text-decoration: underline;
  }
  .espera {
    display: flex;
    flex-direction: column;
    gap: var(--esp-3);
  }
  .espera span {
    height: 18px;
    border-radius: 6px;
    background: var(--superficie-2);
    animation: respirar 1.4s ease-in-out infinite alternate;
  }
  .espera span:nth-child(1) {
    width: 62%;
  }
  .espera span:nth-child(2) {
    width: 44%;
  }
  .espera span:nth-child(3) {
    width: 51%;
  }
  @keyframes respirar {
    to {
      opacity: 0.45;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .espera span {
      animation: none;
    }
  }
</style>
