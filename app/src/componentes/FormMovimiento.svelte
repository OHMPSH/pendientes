<script lang="ts">
  import { untrack } from "svelte";
  import Formulario from "./Formulario.svelte";
  import * as api from "../lib/api";
  import { aCentavos, aPesos, saldo, type Hacer, type Movimiento, type Presupuesto } from "../lib/presupuesto";
  import { diaLocal } from "../lib/texto";

  /** Crea o edita un movimiento. `inicial` trae lo que ya se sabe; `fijo` oculta el tipo y el apartado. */
  let {
    p,
    hacer,
    inicial = {},
    fijo = false,
    boton,
    cerrar,
  }: { p: Presupuesto; hacer: Hacer; inicial?: Partial<Movimiento>; fijo?: boolean; boton?: string; cerrar: () => void } = $props();

  let m = $state(
    untrack(() => ({
      tipo: inicial.tipo ?? ("egreso" as Movimiento["tipo"]),
      monto: aPesos(inicial.monto ?? 0),
      concepto: inicial.concepto ?? "",
      dia: inicial.dia ?? diaLocal(),
      apartadoId: inicial.apartadoId ?? null,
      deudaId: inicial.deudaId ?? null,
    })),
  );
  const esDeuda = $derived(m.tipo === "egreso" && p.apartados.find((a) => a.id === m.apartadoId)?.clase === "deudas");
  const listo = $derived(!!m.concepto.trim() && aCentavos(m.monto) > 0 && !!m.dia);

  // Lo más común al anotar un ingreso es el sueldo: se propone, y se puede cambiar.
  function alCambiarTipo() {
    if (m.tipo !== "ingreso" || m.concepto || m.monto) return;
    m.concepto = "Sueldo";
    m.monto = aPesos(p.salario);
  }
  async function guardar() {
    await hacer(
      api.guardarMovimiento({
        id: inicial.id ?? null,
        tipo: m.tipo,
        monto: aCentavos(m.monto),
        concepto: m.concepto.trim(),
        dia: m.dia,
        apartadoId: m.tipo === "egreso" ? m.apartadoId : null,
        deudaId: esDeuda || fijo ? m.deudaId : null,
        suscripcionId: inicial.suscripcionId ?? null,
      }),
    );
    cerrar();
  }
</script>

<Formulario boton={boton ?? (inicial.id ? "Guardar cambios" : "Guardar movimiento")} {listo} {guardar} cancelar={cerrar}>
  {#if !fijo}
    <label class="etiqueta">
      <span>Tipo</span>
      <select class="campo" bind:value={m.tipo} onchange={alCambiarTipo}>
        <option value="egreso">Egreso (gasté)</option>
        <option value="ingreso">Ingreso (recibí)</option>
      </select>
    </label>
  {/if}
  <label class="etiqueta">
    <span>Cantidad en pesos</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" type="number" min="0" step="0.01" bind:value={m.monto} placeholder="250" autofocus />
  </label>
  <label class="etiqueta">
    <span>Concepto</span>
    <input class="campo" bind:value={m.concepto} placeholder="Por ejemplo, despensa" />
  </label>
  <label class="etiqueta">
    <span>Fecha</span>
    <input class="campo" type="date" bind:value={m.dia} />
  </label>
  {#if !fijo && m.tipo === "egreso"}
    <label class="etiqueta">
      <span>Apartado</span>
      <select class="campo" bind:value={m.apartadoId}>
        <option value={null}>Sin apartado</option>
        {#each p.apartados as a (a.id)}<option value={a.id}>{a.nombre}</option>{/each}
      </select>
    </label>
  {/if}
  {#if !fijo && esDeuda}
    <label class="etiqueta">
      <span>Deuda</span>
      <select class="campo" bind:value={m.deudaId}>
        <option value={null}>Ninguna en especial</option>
        {#each p.deudas.filter((d) => saldo(p, d) > 0 || d.id === m.deudaId) as d (d.id)}<option value={d.id}>{d.nombre}</option>{/each}
      </select>
    </label>
  {/if}
</Formulario>
