<script lang="ts">
  import { untrack } from "svelte";
  import Formulario from "./Formulario.svelte";
  import * as api from "../lib/api";
  import { aCentavos, aPesos, type Hacer, type Presupuesto } from "../lib/presupuesto";

  let { p, hacer, cerrar }: { p: Presupuesto; hacer: Hacer; cerrar?: () => void } = $props();
  let n = $state(untrack(() => ({ salario: aPesos(p.salario), cada: p.cada })));

  async function guardar() {
    await hacer(api.guardarSalario(aCentavos(n.salario), n.cada));
    cerrar?.();
  }
</script>

<Formulario boton="Guardar salario" listo={aCentavos(n.salario) > 0} {guardar} cancelar={cerrar}>
  <label class="etiqueta">
    <span>Salario neto</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" type="number" min="0" step="0.01" bind:value={n.salario} placeholder="9000" autofocus />
  </label>
  <label class="etiqueta">
    <span>Te pagan cada</span>
    <select class="campo" bind:value={n.cada}>
      <option value="semana">semana</option>
      <option value="quincena">quincena</option>
      <option value="mes">mes</option>
    </select>
  </label>
</Formulario>
