<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import MapaConstancia from "../componentes/MapaConstancia.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Icono from "../componentes/Icono.svelte";
  import * as api from "../lib/api";
  import { constancia, DIAS_CORTOS, DIAS_LARGOS, racha, textoDias, tocaEn } from "../lib/rutina";
  import { diaLocal, horaDe } from "../lib/texto";
  import type { Habito } from "../lib/tipos";

  let { vista }: { vista: string } = $props();

  let habitos: Habito[] = $state([]);
  api.habitos().then((h) => (habitos = [...h]));

  const hoy = diaLocal();
  const deHoy = $derived(habitos.filter((h) => tocaEn(h, new Date())));
  const hechos = $derived(deHoy.filter((h) => h.hechos.includes(hoy)).length);
  const hora = (h: Habito) => (h.hora ? horaDe(`2000-01-01T${h.hora}:00`) : "");

  async function marcar(h: Habito) {
    const nuevo = await api.marcarHabito(h.id, hoy);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
  }

  // Hábito nuevo.
  const COLORES = ["#5fb6ff", "#6ff0ad", "#ff9be0", "#b39bff", "#5ff0e8", "#ffc35a", "#ff7d93"];
  let nombre = $state("");
  let dias: number[] = $state([1, 2, 3, 4, 5]);
  let horaNueva = $state("");
  let color = $state(COLORES[0]);
  function alternarDia(d: number) {
    dias = dias.includes(d) ? dias.filter((x) => x !== d) : [...dias, d];
  }
  async function crear(e: SubmitEvent) {
    e.preventDefault();
    if (!nombre.trim() || dias.length === 0) return;
    const h = await api.guardarHabito({ nombre: nombre.trim(), dias, hora: horaNueva || null, color });
    habitos = [...habitos, h];
    nombre = "";
    horaNueva = "";
  }
  async function cambiarHora(h: Habito, valor: string) {
    const nuevo = { ...h, hora: valor || null };
    await api.guardarHabito(nuevo);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
  }
</script>

<div class="pagina">
  {#if vista === "hoy"}
    <Encabezado titulo="Hoy" subtitulo="{hechos} de {deHoy.length} hábitos cumplidos. Toca uno para marcarlo." />

    <ul class="tarjetas">
      {#each deHoy as h (h.id)}
        {@const listo = h.hechos.includes(hoy)}
        <li>
          <button class="tarjeta vidrio" class:listo style:--c={h.color} aria-pressed={listo} onclick={() => marcar(h)}>
            <span class="anillo"><Icono nombre="check" tam={22} /></span>
            <span class="nombre">{h.nombre}</span>
            <span class="pie">
              <span class="racha"><Icono nombre="llama" tam={15} />{racha(h)} {racha(h) === 1 ? "día" : "días"}</span>
              {#if h.hora}<span>{hora(h)}</span>{/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>

    <h2>Constancia de las últimas 12 semanas</h2>
    <ul class="constancia vidrio">
      {#each habitos as h (h.id)}
        <li>
          <div class="info">
            <span class="punto" style:background={h.color}></span>
            <div>
              <span class="nombre-fila">{h.nombre}</span>
              <span class="detalle">{textoDias(h.dias)}</span>
            </div>
          </div>
          <MapaConstancia habito={h} />
          <span class="porcentaje" style:color={h.color}>{constancia(h)}%</span>
        </li>
      {/each}
    </ul>
  {:else}
    <Encabezado titulo="Mis hábitos" subtitulo="Elige los días de cada hábito y, si quieres, una hora para que te avise ntfy." />

    <form class="nuevo vidrio" onsubmit={crear}>
      <input class="campo nombre-campo" placeholder="Nuevo hábito, por ejemplo «Estirar 10 minutos»" bind:value={nombre} aria-label="Nombre del hábito" />
      <div class="dias" role="group" aria-label="Días">
        {#each DIAS_CORTOS as d, i (i)}
          <button type="button" class:activo={dias.includes(i)} aria-pressed={dias.includes(i)} aria-label={DIAS_LARGOS[i]} onclick={() => alternarDia(i)}>{d}</button>
        {/each}
      </div>
      <input class="campo" type="time" bind:value={horaNueva} aria-label="Hora del recordatorio" />
      <div class="colores" role="radiogroup" aria-label="Color">
        {#each COLORES as c (c)}
          <button type="button" role="radio" aria-checked={color === c} aria-label="Color {c}" style:background={c} class:activo={color === c} onclick={() => (color = c)}></button>
        {/each}
      </div>
      <Boton tipo="principal" icono="mas" deshabilitado={!nombre.trim() || dias.length === 0}>Agregar</Boton>
    </form>

    <ul class="lista vidrio">
      {#each habitos as h (h.id)}
        <li>
          <span class="punto" style:background={h.color}></span>
          <div class="info-lista">
            <span class="nombre-fila">{h.nombre}</span>
            <span class="detalle">{textoDias(h.dias)}</span>
          </div>
          <label class="hora-campo">
            <Icono nombre="campana" tam={16} />
            <span class="oculto-visual">Recordatorio de {h.nombre}</span>
            <input type="time" value={h.hora ?? ""} onchange={(e) => cambiarHora(h, e.currentTarget.value)} />
          </label>
          <span class="racha"><Icono nombre="llama" tam={15} />{racha(h)}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .pagina {
    max-width: 1080px;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tarjetas {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: var(--esp-3);
    margin-bottom: var(--esp-6);
  }
  .tarjeta {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--esp-3);
    width: 100%;
    padding: var(--esp-4);
    text-align: left;
    transition:
      background var(--medio) var(--curva),
      border-color var(--medio) var(--curva),
      transform var(--rapido) var(--curva);
  }
  .tarjeta:active {
    transform: scale(0.98);
  }
  .tarjeta.listo {
    border-color: color-mix(in srgb, var(--c) 45%, transparent);
    background: linear-gradient(160deg, color-mix(in srgb, var(--c) 24%, transparent), rgba(255, 255, 255, 0.02));
  }
  .anillo {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 2px solid color-mix(in srgb, var(--c) 60%, transparent);
    border-radius: 50%;
    color: transparent;
    transition:
      background var(--medio) var(--curva),
      color var(--medio) var(--curva);
  }
  .listo .anillo {
    border-color: var(--c);
    background: var(--c);
    color: #0b0d1a;
    box-shadow: 0 0 18px -4px var(--c);
  }
  .anillo :global(svg) {
    stroke-width: 2.6;
  }
  .nombre {
    font-size: var(--t-l);
    font-weight: 600;
  }
  .pie {
    display: flex;
    justify-content: space-between;
    width: 100%;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .racha {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: #ffb547;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  h2 {
    margin: 0 0 var(--esp-3) var(--esp-1);
    font-size: var(--t-l);
  }
  .constancia {
    padding: var(--esp-2) var(--esp-5);
  }
  .constancia li {
    display: grid;
    grid-template-columns: 220px 1fr 56px;
    align-items: center;
    gap: var(--esp-5);
    padding: var(--esp-4) 0;
    border-top: 1px solid var(--borde);
  }
  .constancia li:first-child {
    border-top: 0;
  }
  .info {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-width: 0;
  }
  .info div,
  .info-lista {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .punto {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .nombre-fila {
    font-weight: 500;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .porcentaje {
    font-family: var(--letra-display);
    font-size: var(--t-xl);
    font-weight: 700;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .nuevo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--esp-3);
    margin-bottom: var(--esp-5);
    padding: var(--esp-3);
  }
  .nombre-campo {
    flex: 1 1 260px;
  }
  .dias {
    display: flex;
    gap: 4px;
  }
  .dias button {
    width: 32px;
    height: 32px;
    border: 1px solid var(--borde);
    border-radius: 50%;
    background: transparent;
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .dias button.activo {
    border-color: transparent;
    background: var(--tinte);
    color: #0b0d1a;
  }
  .colores {
    display: flex;
    gap: 6px;
  }
  .colores button {
    width: 22px;
    height: 22px;
    padding: 0;
    border: 2px solid transparent;
    border-radius: 50%;
  }
  .colores button.activo {
    border-color: #fff;
  }
  .lista li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 60px;
    padding: 0 var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  .lista li:first-child {
    border-top: 0;
  }
  .info-lista {
    flex: 1;
  }
  .hora-campo {
    display: flex;
    align-items: center;
    gap: var(--esp-1);
    color: var(--texto-3);
  }
  .hora-campo input {
    border: 0;
    background: none;
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
    .constancia li {
      grid-template-columns: 1fr 56px;
    }
    .constancia li :global(.mapa) {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }
</style>
