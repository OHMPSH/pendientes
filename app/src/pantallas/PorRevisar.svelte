<script lang="ts">
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Encabezado from "../componentes/Encabezado.svelte";
  import TarjetaRevision from "../componentes/TarjetaRevision.svelte";
  import * as api from "../lib/api";
  import type { Revision } from "../lib/tipos";

  let { alCambiar }: { alCambiar: () => void } = $props();

  let lista: Revision[] = $state([]);
  let aviso = $state("");
  api.porRevisar().then((r) => (lista = [...r]));

  async function asignar(r: Revision, fila: number) {
    const res = await api.asignar(r.id, fila);
    aviso = res.escritoEnExcel
      ? `Listo: la fila ${fila} quedó como ${res.estado} en tu Excel.`
      : res.enEspera
        ? `Tu Excel está abierto: el cambio en la fila ${fila} se escribirá en la siguiente revisión.`
        : res.estado
          ? `Listo: la fila ${fila} quedó como ${res.estado}.`
          : `Listo: el correo quedó ligado a la fila ${fila}.`;
    quitar(r);
  }

  async function descartar(r: Revision) {
    await api.descartar(r.id);
    aviso = "Correo descartado.";
    quitar(r);
  }

  function quitar(r: Revision) {
    lista = lista.filter((x) => x.id !== r.id);
    alCambiar();
  }
</script>

<div class="pagina">
  <Encabezado
    titulo="Por revisar"
    subtitulo="Correos de postulaciones que no pude ligar solos a una vacante. Elige la fila correcta o descártalos."
  />

  <p class="aviso" role="status">{aviso}</p>

  {#if lista.length === 0}
    <p class="vacio">No hay correos por revisar. El motor revisa tu correo cada hora.</p>
  {:else}
    <div class="lista">
      {#each lista as r (r.id)}
        <div animate:flip={{ duration: 200 }} out:fade={{ duration: 150 }}>
          <TarjetaRevision {r} asignar={(f) => asignar(r, f)} descartar={() => descartar(r)} />
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .pagina {
    max-width: 920px;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
  }
  .lista {
    display: flex;
    flex-direction: column;
    gap: var(--esp-3);
  }
  .aviso {
    min-height: 1.45em;
    margin: calc(-1 * var(--esp-3)) 0 var(--esp-3);
    color: var(--exito);
    font-size: var(--t-s);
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
