<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { fade } from "svelte/transition";
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import TarjetaRevision from "../componentes/TarjetaRevision.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { confirmar } from "../lib/confirmar.svelte";
  import { cuantos } from "../lib/texto";
  import { cambios, Carga } from "../lib/carga.svelte";
  import type { Revision } from "../lib/tipos";

  let { alCambiar }: { alCambiar: () => void } = $props();

  let lista: Revision[] = $state([]);
  const carga = new Carga(async () => {
    lista = [...(await api.porRevisar())];
  });
  // Al deshacer un descarte, el correo vuelve a su lugar.
  const alAbrir = cambios.revisiones;
  $effect(() => {
    if (cambios.revisiones !== alAbrir) untrack(carga.leer);
  });

  async function asignar(r: Revision, fila: number) {
    const res = await api.asignar(r.id, fila);
    const texto = res.escritoEnExcel
      ? `Listo: la fila ${fila} quedó como ${res.estado} en tu Excel.`
      : res.enEspera
        ? `Tu Excel está abierto: el cambio en la fila ${fila} se escribirá en la siguiente revisión.`
        : res.estado
          ? `Listo: la fila ${fila} quedó como ${res.estado}.`
          : `Listo: el correo quedó ligado a la fila ${fila}.`;
    mostrarAviso(texto);
    quitar(r);
  }

  async function descartar(r: Revision) {
    await api.descartar(r.id);
    quitar(r);
    mostrarAviso("Correo descartado.", {
      texto: "Deshacer",
      hacer: async () => {
        await api.recuperar(r.id, r.motivo);
        cambios.revisiones += 1;
        alCambiar();
      },
    });
  }

  // «Completado» aquí es lo mismo que descartar: sale de la lista sin tocar el Excel.
  let completando = $state(false);
  async function completarTodo() {
    const vistos = [...lista];
    const cierres = vistos.filter((r) => r.estado === "Finalizado" || r.estado === "Rechazado").length;
    const si = await confirmar({
      titulo: "¿Marcar todo como completado?",
      texto:
        `Se ${vistos.length === 1 ? "quitará 1 correo" : `quitarán ${vistos.length} correos`} de esta lista. Tu Excel no cambia.` +
        (cierres ? ` ${cuantos(cierres, "avisa", "avisan")} de una postulación cerrada: si quieres anotarlo en tu Excel, asigna esos correos antes.` : ""),
      boton: "Marcar todo",
    });
    if (!si) return;
    completando = true;
    try {
      const hechos = new Set(await api.descartarTodos(vistos.map((r) => r.id)));
      lista = lista.filter((r) => !hechos.has(r.id));
      alCambiar();
      mostrarAviso(`${cuantos(hechos.size, "correo completado", "correos completados")}.`, {
        texto: "Deshacer",
        hacer: async () => {
          try {
            for (const r of vistos) if (hechos.has(r.id)) await api.recuperar(r.id, r.motivo);
          } finally {
            cambios.revisiones += 1;
            alCambiar();
          }
        },
      });
    } catch {
      // El error ya se muestra en la franja de aviso.
    } finally {
      completando = false;
    }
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
  >
    {#snippet acciones()}
      {#if lista.length}
        <Boton icono="check" deshabilitado={completando} onclick={completarTodo}>Marcar todo como completado</Boton>
      {/if}
    {/snippet}
  </Encabezado>

  <Cargando {carga} filas={3} alto={210}>
  {#if lista.length === 0}
    <p class="vacio">No hay correos por revisar. El motor revisa tu correo cada media hora.</p>
  {:else}
    <div class="lista">
      {#each lista as r (r.id)}
        <div animate:flip={{ duration: 200 }} out:fade={{ duration: 150 }}>
          <TarjetaRevision {r} asignar={(f) => asignar(r, f)} descartar={() => descartar(r)} />
        </div>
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
  .vacio {
    color: var(--texto-2);
  }
  @media (max-width: 1100px) {
    .pagina {
      padding: var(--esp-5);
    }
  }
</style>
