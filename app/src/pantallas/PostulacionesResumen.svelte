<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import Embudo from "../componentes/Embudo.svelte";
  import ChipEstado from "../componentes/ChipEstado.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import { Carga } from "../lib/carga.svelte";
  import * as api from "../lib/api";
  import { cuantos, relativa } from "../lib/texto";
  import type { Resumen } from "../lib/tipos";

  let { ir, verEtapa }: { ir: (vista: string) => void; verEtapa: (etapa: string) => void } = $props();

  let resumen: Resumen | null = $state(null);
  const carga = new Carga(async () => {
    resumen = await api.resumen();
  });
</script>

<div class="pagina">
  {#if !resumen}<Encabezado titulo="Resumen" />{/if}
  <Cargando {carga} filas={2} alto={180}>
  {#if resumen}
    <Encabezado titulo="Resumen" subtitulo="{cuantos(resumen.activas, 'postulación activa', 'postulaciones activas')}. Revisé tu correo por última vez {relativa(resumen.ultimaRevision)}">
      {#snippet acciones()}
        {#if resumen?.porRevisar}
          <Boton tipo="principal" icono="revisar" onclick={() => ir("revisar")}>Revisar {cuantos(resumen.porRevisar, "correo", "correos")}</Boton>
        {/if}
      {/snippet}
    </Encabezado>

    <Embudo porEstado={resumen.porEstado} cerradas={resumen.cerradas} alElegir={verEtapa} />

    <section class="tarjeta recientes">
      <h2>Cambios recientes</h2>
      {#if resumen.recientes.length === 0}
        <p class="vacio">Aún no hay cambios de estado. Aparecerán aquí cuando un correo mueva una postulación.</p>
      {/if}
      <ul>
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
  {/if}
  </Cargando>
</div>

<style>
  .vacio {
    padding: var(--esp-2) 0;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .pagina {
    max-width: 1120px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
  }
  .recientes {
    margin-top: var(--esp-4);
    padding: var(--esp-4) var(--esp-5);
  }
  h2 {
    margin-bottom: var(--esp-2);
    font-size: var(--t-l);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 54px;
    border-top: 1px solid var(--borde);
  }
  li:first-child {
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
  .transicion {
    display: flex;
    align-items: center;
    gap: var(--esp-1);
  }
  .flecha,
  .cuando {
    color: var(--texto-3);
  }
  .cuando {
    flex: none;
    width: 150px;
    white-space: nowrap;
    font-size: var(--t-s);
    text-align: right;
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
    .cuando {
      display: none;
    }
  }
</style>
