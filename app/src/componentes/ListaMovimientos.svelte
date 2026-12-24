<script lang="ts">
  import FormMovimiento from "./FormMovimiento.svelte";
  import MenuMas from "./MenuMas.svelte";
  import * as api from "../lib/api";
  import { mostrarAviso } from "../lib/avisos.svelte";
  import { fecha, pesos, type Hacer, type Movimiento, type Presupuesto } from "../lib/presupuesto";

  let { p, lista, hacer }: { p: Presupuesto; lista: Movimiento[]; hacer: Hacer } = $props();

  let editando: number | null = $state(null);
  const apartado = (m: Movimiento) =>
    m.tipo === "ingreso"
      ? "Ingreso"
      : (p.deudas.find((d) => d.id === m.deudaId)?.nombre ??
        p.apartados.find((a) => a.id === m.apartadoId)?.nombre ??
        "Sin apartado");

  async function eliminar(m: Movimiento) {
    await hacer(api.eliminarMovimiento(m.id!));
    mostrarAviso("Movimiento eliminado.", {
      texto: "Deshacer",
      hacer: () => hacer(api.guardarMovimiento({ ...m, id: null })),
    });
  }
</script>

<ul class="tarjeta">
  {#each lista as m (m.id)}
    {#if editando === m.id}
      <li class="edicion"><FormMovimiento {p} {hacer} inicial={m} cerrar={() => (editando = null)} /></li>
    {:else}
      <li>
        <span class="cuerpo">
          <span class="concepto">{m.concepto}</span>
          <span class="meta">{apartado(m)}</span>
        </span>
        <span class="meta">{fecha(m.dia)}</span>
        <span class="monto" class:ingreso={m.tipo === "ingreso"}>{m.tipo === "ingreso" ? "+" : "−"}{pesos(m.monto)}</span>
        <MenuMas de={m.concepto} editar={() => (editando = m.id)} eliminar={() => eliminar(m)} />
      </li>
    {/if}
  {/each}
</ul>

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
    min-height: 60px;
    padding: var(--esp-2) var(--esp-2) var(--esp-2) var(--esp-4);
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
  .concepto {
    overflow-wrap: anywhere;
  }
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .monto {
    min-width: 96px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }
  .ingreso {
    color: var(--acento);
  }
</style>
