<script lang="ts">
  import * as api from "../lib/api";
  import { aCentavos, aPesos, pesos } from "../lib/presupuesto";
  import type { ModoTrabajo } from "../lib/tipos";

  let { alCambiar }: { alCambiar: () => void } = $props();

  let m: ModoTrabajo | null = $state(null);
  let sueldo: number | null = $state(null);
  let mensaje = $state("");
  const PLAZOS = [15, 30, 45, 60, 90];

  async function leer() {
    m = { ...(await api.modoTrabajo()) };
    sueldo = aPesos(m.sueldoMinimo ?? 0);
  }
  // Un error ya se muestra en la franja de aviso.
  leer().catch(() => {});

  async function guardar(texto: string) {
    if (!m) return false;
    mensaje = "";
    m.sueldoMinimo = aCentavos(sueldo) || null;
    try {
      await api.guardarModoTrabajo($state.snapshot(m));
      mensaje = texto;
      m.porVencer = (await api.modoTrabajo()).porVencer;
      alCambiar();
      return true;
    } catch {
      return false;
    }
  }

  async function cambiarModo(conTrabajo: boolean) {
    if (!m || m.conTrabajo === conTrabajo) return;
    m.conTrabajo = conTrabajo;
    if (!conTrabajo) {
      if (!(await guardar("Listo: vuelves a ver todo lo de tus postulaciones."))) m.conTrabajo = true;
      return;
    }
    if (!(await guardar("Listo: en Postulaciones ves solo las que pagan más."))) {
      m.conTrabajo = false;
      return;
    }
  }
</script>

{#if m}
  <section>
    <h2>Postulaciones</h2>
    <div class="tarjeta">
      <div class="fila">
        <div class="datos">
          <span class="nombre" id="modo-trabajo">Situación</span>
          <span class="ayuda">
            {m.conTrabajo
              ? "Ves y te aviso solo de tus postulaciones que pagan más. Los cierres se siguen anotando en tu Excel."
              : "Te aviso de todo lo que pase con tus postulaciones."}
          </span>
        </div>
        <div class="modos" role="radiogroup" aria-labelledby="modo-trabajo">
          {#each [{ v: false, t: "Busco trabajo" }, { v: true, t: "Tengo trabajo" }] as o (o.t)}
            <label class:elegido={m.conTrabajo === o.v}>
              <input type="radio" name="modo-trabajo" checked={m.conTrabajo === o.v} onchange={() => cambiarModo(o.v)} />
              {o.t}
            </label>
          {/each}
        </div>
      </div>
      {#if m.conTrabajo}
        <label class="fila">
          <span class="datos">
            <span class="nombre">Mostrar las que pagan más de</span>
            <span class="ayuda">
              Pesos al mes, según «Sueldo mensual» de tu Excel. Las que no lo dicen no aparecen. {m.sueldoActual
                ? `Vacío: uso tu salario de Presupuesto, ${pesos(m.sueldoActual)}.`
                : "Escríbelo aquí o anota tu salario en Presupuesto."}
            </span>
          </span>
          <input
            class="sueldo"
            type="number"
            min="0"
            step="500"
            placeholder={m.sueldoActual ? String(Math.round(m.sueldoActual / 100)) : ""}
            bind:value={sueldo}
            onchange={() => guardar("Guardado.")}
          />
        </label>
      {/if}
      <label class="fila">
        <span class="datos">
          <span class="nombre">Rechazar las que no respondan</span>
          <span class="ayuda">
            {#if !m.diasSinRespuesta}
              Siguen activas aunque no te contesten.
            {:else if m.porVencer}
              En la próxima revisión se {m.porVencer === 1 ? "cierra 1 postulación" : `cierran ${m.porVencer} postulaciones`}, también en tu Excel.
            {:else}
              Se cuenta desde el último correo. Se cierran también en tu Excel; hoy ninguna cumple el plazo.
            {/if}
          </span>
        </span>
        <select
          class="plazo"
          value={m.diasSinRespuesta}
          onchange={(e) => {
            if (!m) return;
            m.diasSinRespuesta = Number(e.currentTarget.value);
            guardar("Guardado.");
          }}
        >
          {#each PLAZOS as d (d)}<option value={d}>A los {d} días</option>{/each}
          <option value={0}>Nunca</option>
        </select>
      </label>
    </div>
    <p class="mensaje" role="status">{mensaje}</p>
  </section>
{/if}

<style>
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .fila {
    display: flex;
    align-items: center;
    gap: var(--esp-4);
    min-height: 60px;
    padding: var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  .fila:first-child {
    border-top: 0;
  }
  .datos {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .nombre {
    font-weight: 500;
  }
  .ayuda {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .modos {
    display: flex;
    flex: none;
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    overflow: hidden;
  }
  .modos label {
    display: flex;
    align-items: center;
    min-height: 36px;
    padding: 0 var(--esp-3);
    color: var(--texto-2);
    font-size: var(--t-s);
    cursor: pointer;
  }
  .modos label.elegido {
    background: var(--acento-fondo);
    color: var(--acento);
    font-weight: 600;
  }
  .modos label:focus-within {
    outline: 2px solid var(--acento);
    outline-offset: -2px;
  }
  .modos input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .plazo {
    flex: none;
    height: 36px;
    padding: 0 var(--esp-2);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: var(--superficie);
    color: inherit;
  }
  .sueldo {
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
  }
  .sueldo {
    width: 130px;
    height: 34px;
    padding: 0 var(--esp-2);
  }
  .mensaje {
    min-height: 1.45em;
    margin: var(--esp-2) 0 0 var(--esp-1);
    color: var(--exito);
    font-size: var(--t-s);
  }
  @media (max-width: 720px) {
    .fila {
      flex-wrap: wrap;
    }
  }
</style>
