<script lang="ts">
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import FormSuscripcion from "../componentes/FormSuscripcion.svelte";
  import MenuMas from "../componentes/MenuMas.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { confirmar } from "../lib/confirmar.svelte";
  import { alMes, fecha, frecuencia, pesos, suma, type Hacer, type Presupuesto, type Suscripcion } from "../lib/presupuesto";
  import { diasHasta } from "../lib/texto";

  let { p, hacer }: { p: Presupuesto; hacer: Hacer } = $props();
  let creando = $state(false);
  let editando: number | null = $state(null);

  const mensual = $derived(suma(p.suscripciones.filter((s) => !s.cancelar), alMes));
  const vencida = (s: Suscripcion) => s.cancelar && diasHasta(s.proximo) <= 0;

  async function eliminar(s: Suscripcion) {
    const si = await confirmar({
      titulo: "¿Eliminar suscripción?",
      texto: `Se eliminará «${s.nombre}» de esta lista y ya no te avisaré. No la cancela con el servicio; lo que ya pagaste sigue en el historial.`,
      boton: "Eliminar",
    });
    if (si) await hacer(api.eliminarSuscripcion(s.id!));
  }
  async function yaCancelada(s: Suscripcion) {
    await hacer(api.eliminarSuscripcion(s.id!));
    mostrarAviso(`${s.nombre} salió de tus suscripciones.`, {
      texto: "Deshacer",
      hacer: () => hacer(api.guardarSuscripcion({ ...s, id: null })),
    });
  }
</script>

<Encabezado titulo="Suscripciones" subtitulo={p.suscripciones.length ? `Pagas unos ${pesos(mensual)} al mes, ${pesos(mensual * 12)} al año.` : ""}>
  {#snippet acciones()}
    {#if !creando}<Boton tipo="principal" icono="mas" onclick={() => (creando = true)}>Nueva suscripción</Boton>{/if}
  {/snippet}
</Encabezado>

{#if creando}<FormSuscripcion {hacer} cerrar={() => (creando = false)} />{/if}

{#if p.suscripciones.length}
  <ul class="tarjeta">
    {#each p.suscripciones as s (s.id)}
      {#if editando === s.id}
        <li class="edicion"><FormSuscripcion {s} {hacer} cerrar={() => (editando = null)} /></li>
      {:else}
        <li>
          <span class="cuerpo">
            <span class="nombre">{s.nombre}</span>
            {#if vencida(s)}
              <span class="mal">El cobro era el {fecha(s.proximo)}. ¿Ya la cancelaste?</span>
            {:else if s.cancelar}
              <span class="cancelar">Cancélala antes del {fecha(s.proximo)}</span>
            {:else}
              <span class="meta">Próximo cobro: {fecha(s.proximo)}</span>
            {/if}
          </span>
          {#if s.cancelar}<Boton onclick={() => yaCancelada(s)}>Ya la cancelé</Boton>{/if}
          <span class="precio"><strong>{pesos(s.monto)}</strong><span class="meta">{frecuencia(s)}</span></span>
          <MenuMas de={s.nombre} editar={() => (editando = s.id)} eliminar={() => eliminar(s)} />
        </li>
      {/if}
    {/each}
  </ul>
  <p class="nota">Cada cobro pasa solo al historial en su fecha. Las que vas a cancelar no se registran ni cuentan en tu presupuesto.</p>
{:else if !creando}
  <p class="vacio">Agrega lo que pagas cada cierto tiempo y te aviso antes de cada cobro.</p>
{/if}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-4);
    min-height: 68px;
    padding: var(--esp-3) var(--esp-2) var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  .edicion {
    padding: var(--esp-3);
  }
  .edicion :global(form) {
    flex: 1;
    margin: 0;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .nombre {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .meta,
  .nota {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .cancelar,
  .mal {
    color: var(--acento);
    font-size: var(--t-s);
  }
  .mal {
    color: var(--peligro);
  }
  .precio {
    display: flex;
    flex-direction: column;
    min-width: 88px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .nota {
    max-width: 70ch;
    margin-top: var(--esp-3);
  }
</style>
