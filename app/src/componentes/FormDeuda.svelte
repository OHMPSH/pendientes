<script lang="ts">
  import { untrack } from "svelte";
  import Formulario from "./Formulario.svelte";
  import * as api from "../lib/api";
  import { aCentavos, aPesos, type Deuda, type Hacer } from "../lib/presupuesto";

  let { d, hacer, cerrar }: { d?: Deuda; hacer: Hacer; cerrar: () => void } = $props();

  let n = $state(
    untrack(() => ({
      nombre: d?.nombre ?? "",
      total: aPesos(d?.total ?? 0),
      pago: aPesos(d?.pago ?? 0),
      dia: d?.dia ?? (null as number | null),
    })),
  );
  const listo = $derived(!!n.nombre.trim() && aCentavos(n.total) > 0);

  async function guardar() {
    await hacer(
      api.guardarDeuda({
        id: d?.id ?? null,
        nombre: n.nombre.trim(),
        total: aCentavos(n.total),
        pago: aCentavos(n.pago),
        dia: n.dia ? Math.round(n.dia) : null,
      }),
    );
    cerrar();
  }
</script>

<Formulario boton={d ? "Guardar cambios" : "Agregar deuda"} {listo} {guardar} cancelar={cerrar}>
  <label class="etiqueta ancho">
    <span>Qué debes</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" bind:value={n.nombre} placeholder="Por ejemplo, tarjeta de crédito" autofocus />
  </label>
  <label class="etiqueta">
    <span>{d ? "Deuda total, sin restar abonos" : "Cuánto debes hoy"}</span>
    <input class="campo" type="number" min="0" step="0.01" bind:value={n.total} placeholder="8000" />
  </label>
  <label class="etiqueta">
    <span>Pago al mes (opcional)</span>
    <input class="campo" type="number" min="0" step="0.01" bind:value={n.pago} placeholder="1000" />
  </label>
  <label class="etiqueta">
    <span>Día de pago (opcional)</span>
    <input class="campo" type="number" min="1" max="31" step="1" bind:value={n.dia} placeholder="15" />
  </label>
</Formulario>
