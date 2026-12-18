<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import Embudo from "../componentes/Embudo.svelte";
  import ChipEstado from "../componentes/ChipEstado.svelte";
  import Boton from "../componentes/Boton.svelte";
  import * as api from "../lib/api";
  import { diasHasta, larga, relativa, saludo } from "../lib/texto";
  import type { Pantalla } from "../lib/navegacion";
  import type { Pendiente, Resumen, Revision } from "../lib/tipos";

  let { ir }: { ir: (p: Pantalla) => void } = $props();

  let resumen: Resumen | null = $state(null);
  let correos: Revision[] = $state([]);
  api.resumen().then((r) => (resumen = r));
  api.porRevisar().then((r) => (correos = r.slice(0, 3)));

  /** Pendientes para hoy: vencidos primero, luego evaluaciones, sin repetir. */
  const paraHoy = $derived.by(() => {
    if (!resumen) return [];
    const vistos = new Set<number>();
    return [...resumen.vencidos, ...resumen.evaluaciones]
      .filter((p) => (vistos.has(p.id) ? false : (vistos.add(p.id), true)))
      .sort((a, b) => (a.limite ?? "9").localeCompare(b.limite ?? "9"));
  });

  function cuando(p: Pendiente): { texto: string; tarde: boolean } {
    if (!p.limite) return { texto: "", tarde: false };
    const d = diasHasta(p.limite);
    if (d < 0) return { texto: d === -1 ? "venció ayer" : `venció hace ${-d} días`, tarde: true };
    if (d === 0) return { texto: "vence hoy", tarde: true };
    return { texto: d === 1 ? "mañana" : `en ${d} días`, tarde: false };
  }
</script>

{#if resumen}
  <div class="pagina">
    <Encabezado
      titulo="{saludo()}, {resumen.nombre}"
      subtitulo="{larga(new Date())}. Revisé tu correo por última vez {relativa(resumen.ultimaRevision)}"
    />

    <Embudo porEstado={resumen.porEstado} cerradas={resumen.cerradas} alElegir={() => ir("postulaciones")} />

    <div class="columnas">
      <section class="panel">
        <h2>Para hoy</h2>
        {#if paraHoy.length === 0}
          <p class="vacio">Nada urgente. Buen momento para postularte a algo nuevo.</p>
        {:else}
          <ul class="lista">
            {#each paraHoy as p (p.id)}
              {@const c = cuando(p)}
              <li>
                <span class="punto" class:urgente={p.prioridad === 3}></span>
                <div class="cuerpo">
                  <span class="titulo">{p.titulo}</span>
                  {#if p.detalle}<span class="detalle">{p.detalle}</span>{/if}
                </div>
                <span class="cuando" class:tarde={c.tarde}>{c.texto}</span>
              </li>
            {/each}
          </ul>
        {/if}
        <div class="pie"><Boton tipo="sutil" onclick={() => ir("pendientes")}>Ver pendientes</Boton></div>
      </section>

      <section class="panel">
        <h2>Correos por revisar <span class="cuenta">{resumen.porRevisar}</span></h2>
        {#if correos.length === 0}
          <p class="vacio">Todo en orden: cada correo encontró su vacante.</p>
        {:else}
          <ul class="lista">
            {#each correos as c (c.id)}
              <li>
                <div class="cuerpo">
                  <span class="titulo">{c.asunto}</span>
                  <span class="detalle">{c.remitente}, {relativa(c.fecha)}</span>
                </div>
              </li>
            {/each}
          </ul>
        {/if}
        <div class="pie">
          <Boton tipo={resumen.porRevisar ? "principal" : "sutil"} onclick={() => ir("revisar")}>Revisar correos</Boton>
        </div>
      </section>
    </div>

    <section class="panel recientes">
      <h2>Cambios recientes</h2>
      <ul class="lista">
        {#each resumen.recientes as r, i (i)}
          <li>
            <div class="cuerpo">
              <span class="titulo">{r.vacante}</span>
              <span class="detalle">{r.empresa}</span>
            </div>
            <div class="transicion">
              {#if r.anterior}<ChipEstado estado={r.anterior} /><span class="flecha" aria-label="cambió a">›</span>{/if}
              <ChipEstado estado={r.nuevo} />
            </div>
            <span class="cuando">{relativa(r.fecha)}</span>
          </li>
        {/each}
      </ul>
    </section>
  </div>
{/if}

<style>
  .pagina {
    max-width: 1180px;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
  }
  .columnas {
    display: grid;
    grid-template-columns: 1.15fr 1fr;
    gap: var(--esp-4);
    margin-top: var(--esp-4);
  }
  .panel {
    display: flex;
    flex-direction: column;
    padding: var(--esp-4) var(--esp-5);
    border: 1px solid var(--borde);
    border-radius: var(--radio-panel);
    background: color-mix(in srgb, var(--superficie) 60%, transparent);
  }
  .recientes {
    margin-top: var(--esp-4);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    margin-bottom: var(--esp-3);
    font-size: var(--t-l);
  }
  .cuenta {
    color: var(--texto-3);
    font-weight: 500;
  }
  .lista {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .lista li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 52px;
    padding: var(--esp-2) 0;
    border-top: 1px solid var(--borde);
  }
  .lista li:first-child {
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
  .punto {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--texto-3);
  }
  .punto.urgente {
    background: var(--estado-test);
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
  .transicion {
    display: flex;
    align-items: center;
    gap: var(--esp-1);
  }
  .flecha {
    color: var(--texto-3);
  }
  .vacio {
    padding: var(--esp-4) 0;
    color: var(--texto-2);
  }
  .pie {
    margin-top: auto;
    padding-top: var(--esp-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
    .columnas {
      grid-template-columns: 1fr;
    }
  }
</style>
