<script lang="ts">
  import { untrack } from "svelte";
  import Formulario from "./Formulario.svelte";
  import * as api from "../lib/api";
  import { aCentavos, aPesos, type Apartado, type Hacer } from "../lib/presupuesto";

  let { a, hacer, cerrar }: { a?: Apartado; hacer: Hacer; cerrar: () => void } = $props();

  const puedeSolo = $derived(a?.clase === "suscripciones" || a?.clase === "deudas");
  let n = $state(
    untrack(() => ({
      nombre: a?.nombre ?? "",
      modo: a?.modo ?? ("monto" as Apartado["modo"]),
      valor: (a ? (a.modo === "monto" ? aPesos(a.valor) : a.valor) : null) as number | null,
    })),
  );

  async function guardar() {
    await hacer(
      api.guardarApartado({
        id: a?.id ?? null,
        nombre: n.nombre.trim(),
        clase: a?.clase ?? "gasto",
        modo: n.modo,
        valor: n.modo === "monto" ? aCentavos(n.valor) : n.modo === "porcentaje" ? Math.round(n.valor ?? 0) : 0,
      }),
    );
    cerrar();
  }
</script>

<Formulario boton={a ? "Guardar cambios" : "Agregar apartado"} listo={!!n.nombre.trim()} {guardar} cancelar={cerrar}>
  <label class="etiqueta">
    <span>Apartado</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" bind:value={n.nombre} placeholder="Por ejemplo, mascotas" autofocus />
  </label>
  <label class="etiqueta">
    <span>Cómo se calcula</span>
    <select class="campo" bind:value={n.modo}>
      <option value="monto">Cantidad fija al mes</option>
      <option value="porcentaje">Porcentaje del salario</option>
      {#if puedeSolo}<option value="automatico">Suma de la lista</option>{/if}
    </select>
  </label>
  {#if n.modo !== "automatico"}
    <label class="etiqueta">
      <span>{n.modo === "porcentaje" ? "Porcentaje" : "Pesos al mes"}</span>
      <input class="campo" type="number" min="0" max={n.modo === "porcentaje" ? 100 : undefined} step={n.modo === "porcentaje" ? 1 : 0.01} bind:value={n.valor} placeholder={n.modo === "porcentaje" ? "10" : "1500"} />
    </label>
  {/if}
</Formulario>
