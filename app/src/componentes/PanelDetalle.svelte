<script lang="ts">
  import ChipEstado from "./ChipEstado.svelte";
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import { corta } from "../lib/texto";
  import type { Accesos, Cambio, Vacante } from "../lib/tipos";

  let { vacante, cerrar }: { vacante: Vacante; cerrar: () => void } = $props();

  let historial: Cambio[] = $state([]);
  let accesos: Accesos | null = $state(null);
  $effect(() => {
    const id = vacante.id;
    accesos = null;
    // Si ya se abrió otra, la respuesta tarde no cuenta.
    api.historial(id).then((h) => id === vacante.id && (historial = h));
    api.accesos(id).then(
      (a) => id === vacante.id && (accesos = a),
      () => {},
    );
  });

  const ORIGEN = { correo: "por correo", manual: "a mano", excel: "desde el Excel", plazo: "por falta de respuesta" };
  const datos = $derived([
    ["Lugar", vacante.lugar],
    ["Sueldo", vacante.sueldo],
    ["Horario", vacante.modalidad],
    ["Plataforma", vacante.plataforma],
    ["Fila del Excel", String(vacante.fila)],
  ].filter(([, v]) => v));
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && cerrar()} />

<aside aria-label="Detalle de la postulación">
  <header>
    <div>
      <h2>{vacante.puesto}</h2>
      <p>{vacante.empresa}</p>
    </div>
    <Boton tipo="sutil" icono="cerrar" titulo="Cerrar (Esc)" onclick={cerrar} />
  </header>

  <div class="estado">
    <ChipEstado estado={vacante.estado} />
    {#if !vacante.activa}<span class="nota">Ya no sigue activa</span>{/if}
  </div>

  {#if accesos && (accesos.correo || accesos.pagina)}
    {@const correo = accesos.correo}
    <div class="accesos">
      {#if correo}
        <Boton icono="correo" titulo={correo.asunto} onclick={() => api.abrirCorreo(correo.id).catch(() => {})}>Abrir último correo</Boton>
      {/if}
      {#if accesos.pagina}
        <Boton icono="abrir" titulo="Abre tus postulaciones en {vacante.plataforma}" onclick={() => api.abrirPlataforma(vacante.id).catch(() => {})}>
          Ver en {vacante.plataforma}
        </Boton>
      {/if}
      <p>{correo ? `${corta(correo.fecha)}: ${correo.asunto}` : "Todavía no llega ningún correo de esta postulación."}</p>
    </div>
  {/if}

  <dl>
    {#each datos as [k, v] (k)}
      <dt>{k}</dt>
      <dd>{v}</dd>
    {/each}
  </dl>

  {#if vacante.requisitos}
    <h3>Lo que piden</h3>
    <p class="texto">{vacante.requisitos}</p>
  {/if}

  {#if vacante.notas}
    <h3>Notas</h3>
    <p class="texto notas">{vacante.notas}</p>
  {/if}

  <h3>Historial</h3>
  <ol class="historial">
    {#each historial as h, i (i)}
      <li>
        <div class="linea"><ChipEstado estado={h.nuevo} /><span class="cuando">{corta(h.fecha)}, {ORIGEN[h.origen]}</span></div>
        <p>{h.detalle}</p>
      </li>
    {/each}
  </ol>
</aside>

<style>
  aside {
    width: clamp(320px, 32vw, 400px);
    flex: none;
    height: 100%;
    overflow-y: auto;
    padding: var(--esp-4) var(--esp-5) var(--esp-5);
    /* Empieza bajo la franja de la ventana: la esquina redonda lo hace ver como un panel. */
    border: 1px solid var(--borde);
    border-width: 1px 0 0 1px;
    border-top-left-radius: var(--radio-panel);
    background: var(--capa);
    animation: entrar var(--medio) var(--curva);
  }
  @keyframes entrar {
    from {
      transform: translateX(16px);
      opacity: 0;
    }
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--esp-3);
  }
  h2 {
    font-size: var(--t-xl);
  }
  header p {
    margin-top: var(--esp-1);
    color: var(--texto-2);
  }
  .estado {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    margin: var(--esp-4) 0 var(--esp-5);
  }
  .accesos {
    display: flex;
    flex-wrap: wrap;
    gap: var(--esp-2);
    margin-bottom: var(--esp-5);
  }
  .accesos p {
    flex-basis: 100%;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .nota {
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: var(--esp-2) var(--esp-4);
    margin: 0;
  }
  dt {
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  dd {
    margin: 0;
  }
  h3 {
    margin: var(--esp-5) 0 var(--esp-2);
    font-size: var(--t-m);
  }
  .texto {
    color: var(--texto-2);
    max-width: 60ch;
  }
  .notas {
    white-space: pre-line;
  }
  .historial {
    margin: 0;
    padding: 0 0 0 var(--esp-4);
    list-style: none;
    border-left: 2px solid var(--borde);
  }
  .historial li {
    position: relative;
    padding: 0 0 var(--esp-4);
  }
  .historial li::before {
    content: "";
    position: absolute;
    left: calc(-1 * var(--esp-4) - 6px);
    top: 7px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--superficie);
    border: 2px solid var(--texto-3);
  }
  .linea {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
  }
  .cuando {
    color: var(--texto-3);
    font-size: var(--t-xs);
  }
  .historial p {
    margin-top: var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
</style>
