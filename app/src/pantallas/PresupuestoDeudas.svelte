<script lang="ts">
  import Avance from "../componentes/Avance.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import FormDeuda from "../componentes/FormDeuda.svelte";
  import FormMovimiento from "../componentes/FormMovimiento.svelte";
  import ListaMovimientos from "../componentes/ListaMovimientos.svelte";
  import MenuMas from "../componentes/MenuMas.svelte";
  import * as api from "../lib/api";
  import { confirmar } from "../lib/confirmar.svelte";
  import { abonado, fecha, pesos, proximoPago, saldo, suma, type Deuda, type Hacer, type Presupuesto } from "../lib/presupuesto";

  let { p, hacer }: { p: Presupuesto; hacer: Hacer } = $props();
  let creando = $state(false);
  let editando: number | null = $state(null);
  let abonando: number | null = $state(null);

  const debe = $derived(suma(p.deudas, (d) => saldo(p, d)));
  const abonos = $derived(p.movimientos.filter((m) => m.deudaId !== null));

  function detalle(d: Deuda): string {
    if (saldo(p, d) === 0) return "Pagada";
    const pago = d.pago ? `Pagas ${pesos(d.pago)} al mes` : "Sin pago mensual fijo";
    return d.dia ? `${pago}, vence el ${fecha(proximoPago(d.dia))}` : pago;
  }
  async function eliminar(d: Deuda) {
    const si = await confirmar({
      titulo: "¿Eliminar deuda?",
      texto: `Se eliminará «${d.nombre}» de esta lista. Sus abonos se quedan en el historial.`,
      boton: "Eliminar",
    });
    if (si) await hacer(api.eliminarDeuda(d.id!));
  }
</script>

<Encabezado titulo="Deudas" subtitulo={p.deudas.length ? (debe ? `Debes ${pesos(debe)} en total.` : "No debes nada.") : ""}>
  {#snippet acciones()}
    {#if !creando}<Boton tipo="principal" icono="mas" onclick={() => (creando = true)}>Nueva deuda</Boton>{/if}
  {/snippet}
</Encabezado>

{#if creando}<FormDeuda {hacer} cerrar={() => (creando = false)} />{/if}

{#each p.deudas as d (d.id)}
  {@const queda = saldo(p, d)}
  {#if editando === d.id}
    <FormDeuda {d} {hacer} cerrar={() => (editando = null)} />
  {:else}
    <section class="tarjeta deuda" aria-label={d.nombre}>
      <div class="linea">
        <h2>{d.nombre}</h2>
        <div class="acciones">
          {#if queda && abonando !== d.id}<Boton onclick={() => (abonando = d.id)}>Registrar abono</Boton>{/if}
          <MenuMas de={d.nombre} editar={() => (editando = d.id)} eliminar={() => eliminar(d)} />
        </div>
      </div>
      <p><strong class="queda">{pesos(queda)}</strong> <span class="meta">por pagar de {pesos(d.total)}</span></p>
      <Avance valor={Math.min(abonado(p, d), d.total)} de={d.total} color="var(--acento)" nombre="Pagado de {d.nombre}" />
      <p class="meta">{detalle(d)}</p>
    </section>
    {#if abonando === d.id}
      <FormMovimiento
        {p}
        {hacer}
        fijo
        boton="Registrar abono"
        inicial={{ tipo: "egreso", deudaId: d.id, concepto: `Abono a ${d.nombre}`, monto: Math.min(d.pago, queda) }}
        cerrar={() => (abonando = null)}
      />
    {/if}
  {/if}
{/each}

{#if !p.deudas.length && !creando}<p class="vacio">No tienes deudas anotadas.</p>{/if}

{#if abonos.length}
  <h2 class="titulo">Abonos</h2>
  <ListaMovimientos {p} lista={abonos} {hacer} />
{/if}

<style>
  .deuda {
    display: flex;
    flex-direction: column;
    gap: var(--esp-2);
    margin-bottom: var(--esp-3);
    padding: var(--esp-3) var(--esp-4) var(--esp-4);
  }
  .linea,
  .acciones {
    display: flex;
    align-items: center;
    gap: var(--esp-2);
  }
  .linea {
    justify-content: space-between;
  }
  h2 {
    min-width: 0;
    font-size: var(--t-l);
    overflow-wrap: anywhere;
  }
  .queda {
    font-size: var(--t-2xl);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .titulo {
    margin: var(--esp-6) 0 var(--esp-3);
  }
</style>
