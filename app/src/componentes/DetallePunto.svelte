<script lang="ts">
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import { agenda, type Cita } from "../lib/agenda";
  import { delDia, horario } from "../lib/calendario";
  import type { Ir } from "../lib/navegacion";
  import { cuandoVence, relativa, separarRemitente, valorLegible } from "../lib/texto";
  import type { Correo, Pendiente, PuntoResumen } from "../lib/tipos";

  /** Lo que hay detrás de un punto del resumen: sus correos, su pendiente o lo de ese día. */
  let { p, ir, abrirCorreo }: { p: PuntoResumen; ir: Ir; abrirCorreo: (id: number) => void } = $props();

  let correos: Correo[] = $state([]);
  let pendiente: Pendiente | null = $state(null);
  let citas: Cita[] = $state([]);

  async function leer() {
    const ids = p.correos.length ? p.correos : p.correo ? [p.correo] : [];
    [correos, pendiente, citas] = await Promise.all([
      ids.length ? api.correosConId(ids) : [],
      p.pendiente ? api.pendientes().then((l) => l.find((x) => x.id === p.pendiente) ?? null) : null,
      p.dia ? agenda().then((l) => delDia(l, p.dia!).filter((c) => (c.calendario === "pagos") === (p.tipo === "pago") && c.calendario !== "pendientes")) : [],
    ]);
  }
  const lectura = leer();
</script>

<div class="detalle">
  {#await lectura}
    <p class="meta">Abriendo…</p>
  {:then}
    {#if pendiente}
      <article>
        <h3>{pendiente.titulo}</h3>
        {#if pendiente.detalle}<p>{pendiente.detalle}</p>{/if}
        <p class="meta">{pendiente.lista}, {pendiente.limite ? cuandoVence(pendiente.limite).texto.toLowerCase() : "sin fecha"}</p>
        <Boton icono="pendientes" onclick={() => ir("pendientes", "todos", { pendiente: p.pendiente! })}>Ver en Pendientes</Boton>
      </article>
    {/if}
    {#each correos as c (c.id)}
      <article>
        <h3>{c.asunto}</h3>
        <p class="meta">{separarRemitente(c.remitente).nombre}, {relativa(c.fecha)}</p>
        {#if c.extracto}<p>{c.extracto}</p>{:else}<p class="meta">El texto completo está en Gmail.</p>{/if}
        {#each c.datos as d (d.etiqueta)}<p>{d.etiqueta}: {valorLegible(d.valor)}</p>{/each}
        <Boton icono="correo" onclick={() => abrirCorreo(c.id)}>Abrir en Gmail</Boton>
      </article>
    {/each}
    {#if p.dia}
      <article>
        {#each citas as c (c.id)}
          <h3>{c.titulo}</h3>
          <p class="meta">{[c.nota ?? horario(c, p.dia), c.lugar].filter(Boolean).join(", ")}</p>
        {:else}
          <p class="meta">Ya no hay nada guardado para ese día.</p>
        {/each}
        <Boton icono="calendario" onclick={() => ir("calendario", "todos", { dia: p.dia! })}>Ver en Calendario</Boton>
      </article>
    {/if}
  {:catch}
    <p class="meta">No se pudo abrir el detalle. Ciérralo y vuelve a intentarlo.</p>
  {/await}
</div>

<style>
  .detalle {
    display: flex;
    flex-direction: column;
    flex-basis: 100%;
    gap: var(--esp-4);
    /* Alineado con el texto del punto, no con su icono. */
    padding: 0 var(--esp-2) var(--esp-4) calc(18px + var(--esp-3));
  }
  article {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--esp-1);
    min-width: 0;
  }
  article :global(button) {
    margin-top: var(--esp-2);
  }
  h3 {
    font-weight: 600;
  }
  h3,
  p {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
</style>
