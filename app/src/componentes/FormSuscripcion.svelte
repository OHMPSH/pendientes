<script lang="ts">
  import { untrack } from "svelte";
  import Formulario from "./Formulario.svelte";
  import * as api from "../lib/api";
  import { aCentavos, aPesos, type Hacer, type Suscripcion } from "../lib/presupuesto";
  import { diaLocal } from "../lib/texto";

  let { s, hacer, cerrar }: { s?: Suscripcion; hacer: Hacer; cerrar: () => void } = $props();

  const PLAZOS = [30, 15, 7, 3, 1, 0];
  const nombrePlazo = (d: number) => (d === 0 ? "El mismo día" : d === 1 ? "1 día" : `${d} días`);
  let n = $state(
    untrack(() => ({
      nombre: s?.nombre ?? "",
      costo: aPesos(s?.monto ?? 0),
      cada: s?.cada ?? 1,
      unidad: s?.unidad ?? ("mes" as Suscripcion["unidad"]),
      proximo: s?.proximo ?? "",
      avisar: [...(s?.avisar ?? [7, 3, 1])],
      cancelar: s?.cancelar ?? false,
    })),
  );
  const listo = $derived(!!n.nombre.trim() && aCentavos(n.costo) > 0 && n.cada >= 1 && !!n.proximo);

  async function guardar() {
    await hacer(
      api.guardarSuscripcion({
        id: s?.id ?? null,
        nombre: n.nombre.trim(),
        monto: aCentavos(n.costo),
        cada: Math.round(n.cada),
        unidad: n.unidad,
        proximo: n.proximo,
        avisar: [...n.avisar].sort((a, b) => b - a),
        cancelar: n.cancelar,
      }),
    );
    cerrar();
  }
</script>

<Formulario boton={s ? "Guardar cambios" : "Agregar suscripción"} {listo} {guardar} cancelar={cerrar}>
  <label class="etiqueta ancho">
    <span>Nombre</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" bind:value={n.nombre} placeholder="Por ejemplo, música" autofocus />
  </label>
  <label class="etiqueta">
    <span>Costo en pesos</span>
    <input class="campo" type="number" min="0" step="0.01" bind:value={n.costo} placeholder="129" />
  </label>
  <div class="etiqueta" role="group" aria-label="Se paga cada">
    <span>Se paga cada</span>
    <div class="cada">
      <input class="campo" type="number" min="1" max="60" step="1" aria-label="Número" bind:value={n.cada} />
      <select class="campo" aria-label="Periodo" bind:value={n.unidad}>
        <option value="semana">{n.cada === 1 ? "semana" : "semanas"}</option>
        <option value="mes">{n.cada === 1 ? "mes" : "meses"}</option>
        <option value="anio">{n.cada === 1 ? "año" : "años"}</option>
      </select>
    </div>
  </div>
  <label class="etiqueta">
    <span>Próximo cobro</span>
    <input class="campo" type="date" min={s ? undefined : diaLocal()} bind:value={n.proximo} />
  </label>
  <fieldset class="ancho">
    <legend>Avisarme antes</legend>
    {#each PLAZOS as d (d)}
      <label><input type="checkbox" value={d} bind:group={n.avisar} />{nombrePlazo(d)}</label>
    {/each}
  </fieldset>
  <label class="ancho opcion">
    <input type="checkbox" bind:checked={n.cancelar} />
    Quiero cancelarla antes del próximo cobro
  </label>
</Formulario>

<style>
  .cada {
    display: flex;
    gap: var(--esp-2);
  }
  .cada input {
    width: 64px;
  }
  .cada select {
    flex: 1;
    min-width: 0;
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: var(--esp-2) var(--esp-4);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    margin-bottom: var(--esp-1);
    padding: 0;
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  fieldset label,
  .opcion {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
    min-height: 32px;
  }
  input[type="checkbox"] {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--acento);
  }
</style>
