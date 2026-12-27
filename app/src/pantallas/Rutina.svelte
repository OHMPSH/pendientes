<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import MapaConstancia from "../componentes/MapaConstancia.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import FormHabito from "../componentes/FormHabito.svelte";
  import MenuMas from "../componentes/MenuMas.svelte";
  import Icono from "../componentes/Icono.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { confirmar } from "../lib/confirmar.svelte";
  import { constancia, racha, textoDias, tocaEn } from "../lib/rutina";
  import { cuantos, diaLocal, horaDe } from "../lib/texto";
  import type { Habito, HabitoNuevo } from "../lib/tipos";

  let { vista, alCambiar }: { vista: string; alCambiar: () => void } = $props();

  let habitos: Habito[] = $state([]);
  const carga = new Carga(async () => {
    habitos = [...(await api.habitos())];
  });

  const hoy = diaLocal();
  const deHoy = $derived(habitos.filter((h) => tocaEn(h, new Date())));
  const hechos = $derived(deHoy.filter((h) => h.hechos.includes(hoy)).length);
  const hora = (h: Habito) => (h.hora ? horaDe(`2000-01-01T${h.hora}:00`) : "");

  async function marcar(h: Habito) {
    const nuevo = await api.marcarHabito(h.id, hoy);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
    alCambiar();
  }

  async function crear(n: HabitoNuevo) {
    habitos = [...habitos, await api.guardarHabito(n)];
    alCambiar();
  }
  let editando: number | null = $state(null);
  async function guardar(h: Habito, n: HabitoNuevo) {
    const nuevo = { ...h, ...n };
    await api.guardarHabito(nuevo);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
    editando = null;
    alCambiar();
  }
  async function eliminar(h: Habito) {
    const si = await confirmar({
      titulo: "¿Eliminar hábito?",
      texto: `Se eliminará «${h.nombre}»${h.hechos.length ? ` con ${cuantos(h.hechos.length, "día cumplido", "días cumplidos")}` : ""}. No se puede deshacer.`,
      boton: "Eliminar",
    });
    if (!si) return;
    await api.eliminarHabito(h.id);
    habitos = habitos.filter((x) => x.id !== h.id);
    mostrarAviso("Hábito eliminado.");
    alCambiar();
  }
  async function cambiarHora(h: Habito, valor: string) {
    const nuevo = { ...h, hora: valor || null };
    await api.guardarHabito(nuevo);
    habitos = habitos.map((x) => (x.id === h.id ? nuevo : x));
  }
</script>

<div class="pagina">
  {#if vista === "hoy"}
    <Encabezado titulo="Hoy" subtitulo={carga.estado === "lista" && deHoy.length ? `${hechos} de ${cuantos(deHoy.length, "hábito cumplido", "hábitos cumplidos")}. Pulsa uno para marcarlo.` : ""} />

    <Cargando {carga} filas={4} alto={124} columnas="repeat(4, 1fr)">
    {#if deHoy.length === 0}
      <p class="vacio">{habitos.length ? "Hoy no toca ningún hábito." : "Aún no tienes hábitos. Agrega el primero en «Mis hábitos»."}</p>
    {/if}
    <ul class="tarjetas">
      {#each deHoy as h (h.id)}
        {@const listo = h.hechos.includes(hoy)}
        <li>
          <button class="tarjeta habito" class:listo aria-pressed={listo} onclick={() => marcar(h)}>
            <span class="anillo"><Icono nombre="check" tam={22} /></span>
            <span class="nombre">{h.nombre}</span>
            <span class="pie">
              <span class="racha"><Icono nombre="llama" tam={15} />{cuantos(racha(h), "día", "días")}</span>
              {#if h.hora}<span>{hora(h)}</span>{/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>

    {#if habitos.length}
    <h2>Constancia de las últimas 12 semanas</h2>
    <ul class="constancia tarjeta">
      {#each habitos as h (h.id)}
        <li>
          <div class="info">
            <span class="punto"></span>
            <div>
              <span class="nombre-fila">{h.nombre}</span>
              <span class="detalle">{textoDias(h.dias)}</span>
            </div>
          </div>
          <MapaConstancia habito={h} />
          <span class="porcentaje">{constancia(h)}%</span>
        </li>
      {/each}
    </ul>
    {/if}
    </Cargando>
  {:else}
    <Encabezado titulo="Mis hábitos" subtitulo="Elige los días de cada hábito y, si quieres, una hora para que te avise el teléfono." />

    <div class="nuevo tarjeta"><FormHabito guardar={crear} /></div>

    <Cargando {carga} filas={5}>
    {#if habitos.length === 0}<p class="vacio">Aún no tienes hábitos. Agrega el primero arriba.</p>{:else}
    <ul class="lista tarjeta">
      {#each habitos as h (h.id)}
        <li>
          {#if editando === h.id}
            <FormHabito habito={h} guardar={(n) => guardar(h, n)} cancelar={() => (editando = null)} />
          {:else}
          <span class="punto"></span>
          <div class="info-lista">
            <span class="nombre-fila">{h.nombre}</span>
            <span class="detalle">{textoDias(h.dias)}</span>
          </div>
          <label class="hora-campo">
            <Icono nombre="campana" tam={16} />
            <span class="oculto-visual">Recordatorio de {h.nombre}</span>
            <input type="time" value={h.hora ?? ""} onchange={(e) => cambiarHora(h, e.currentTarget.value)} />
          </label>
          <span class="racha" title="Racha de días"><Icono nombre="llama" tam={15} />{racha(h)}</span>
          <MenuMas de={h.nombre} editar={() => (editando = h.id)} eliminar={() => eliminar(h)} />
          {/if}
        </li>
      {/each}
    </ul>
    {/if}
    </Cargando>
  {/if}
</div>

<style>
  .pagina {
    max-width: 1080px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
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
  .habito {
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
  .habito:active {
    transform: scale(0.98);
  }
  .habito.listo {
    border-color: var(--acento-borde);
    background: var(--acento-relleno);
  }
  .anillo {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border: 1.5px solid var(--borde-control);
    border-radius: 50%;
    color: transparent;
    transition:
      background var(--medio) var(--curva),
      color var(--medio) var(--curva);
  }
  .listo .anillo {
    border-color: var(--acento);
    background: var(--acento);
    color: var(--sobre-acento);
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
    color: var(--texto-2);
    font-weight: 600;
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
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--texto-3);
  }
  .nombre-fila {
    font-weight: 500;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .porcentaje {
    color: var(--texto);
    font-family: var(--letra-display);
    font-size: var(--t-xl);
    font-weight: 600;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .nuevo {
    margin-bottom: var(--esp-5);
    padding: var(--esp-4);
  }
  /* Sobre el relleno cobre el gris no alcanza el contraste mínimo. */
  .listo .pie,
  .listo .racha {
    color: var(--texto);
  }
  .vacio {
    color: var(--texto-2);
  }
  .lista li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 60px;
    padding: var(--esp-2) var(--esp-4);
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
