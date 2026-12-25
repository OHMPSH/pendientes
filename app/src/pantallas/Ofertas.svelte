<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { Carga } from "../lib/carga.svelte";
  import { relativa, separarRemitente } from "../lib/texto";
  import type { CorreoOferta } from "../lib/tipos";

  let { alCambiar }: { alCambiar: () => void } = $props();

  let lista: CorreoOferta[] = $state([]);
  const carga = new Carga(async () => {
    lista = [...(await api.ofertas())];
  });

  async function quitar(c: CorreoOferta) {
    try {
      await api.ofertaVista(c.id, true);
    } catch {
      return; // El error ya se muestra en la franja de aviso.
    }
    lista = lista.filter((x) => x.id !== c.id);
    alCambiar();
    mostrarAviso("Oferta quitada.", {
      texto: "Deshacer",
      hacer: async () => {
        await api.ofertaVista(c.id, false);
        await carga.leer();
        alCambiar();
      },
    });
  }
</script>

<div class="pagina">
  <Encabezado titulo="Ofertas" subtitulo="Pagan más que tu sueldo o son de una empresa reconocida. Lo cambias en Ajustes." />

  <Cargando {carga} filas={3} alto={130}>
    {#if lista.length === 0}
      <p class="vacio">No hay ofertas nuevas que te convengan. Cuando llegue una a tu correo, aparecerá aquí.</p>
    {:else}
      <div class="lista">
        {#each lista as c (c.id)}
          <article class="tarjeta" animate:flip={{ duration: 200 }} out:fade={{ duration: 150 }}>
            <header>
              <span>{separarRemitente(c.remitente).nombre}</span>
              <span>{relativa(c.fecha)}</span>
            </header>
            <ul>
              {#each c.ofertas as o, i (i)}
                <li>
                  <div class="datos">
                    <h3>{o.puesto}</h3>
                    <span class="empresa">{o.empresa}</span>
                  </div>
                  <div class="motivo">
                    {#if o.sueldo}<span class="sueldo" class:mejor={o.pagaMas}>{o.sueldo}</span>{/if}
                    <span class="por">{o.pagaMas ? "Paga más que tu sueldo" : "Empresa reconocida"}</span>
                  </div>
                </li>
              {/each}
            </ul>
            <footer>
              <Boton tipo="sutil" onclick={() => quitar(c)}>Quitar</Boton>
              <Boton onclick={() => api.abrirCorreo(c.id).catch(() => {})}>Abrir en Gmail</Boton>
            </footer>
          </article>
        {/each}
      </div>
    {/if}
  </Cargando>
</div>

<style>
  .pagina {
    max-width: 920px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
  }
  .lista {
    display: flex;
    flex-direction: column;
    gap: var(--esp-3);
  }
  article {
    padding: var(--esp-4) var(--esp-5);
  }
  header {
    display: flex;
    justify-content: space-between;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--esp-4);
    padding: var(--esp-3) 0;
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  .datos,
  .motivo {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .motivo {
    flex: none;
    max-width: 45%;
    text-align: right;
  }
  h3 {
    margin: 0;
    font-size: var(--t-l);
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .empresa,
  .por {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .sueldo {
    font-weight: 600;
  }
  .mejor {
    color: var(--acento);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
  }
</style>
