<script lang="ts">
  import Avance from "../componentes/Avance.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import FormApartado from "../componentes/FormApartado.svelte";
  import FormMovimiento from "../componentes/FormMovimiento.svelte";
  import ListaMovimientos from "../componentes/ListaMovimientos.svelte";
  import { asignado, delMes, mesActual, pesos, suma, type Hacer, type Presupuesto } from "../lib/presupuesto";

  let { p, hacer }: { p: Presupuesto; hacer: Hacer } = $props();
  let abierto: "apartar" | "meta" | null = $state(null);

  const a = $derived(p.apartados.find((x) => x.clase === "ahorro")!);
  const lista = $derived(p.movimientos.filter((m) => m.apartadoId === a.id));
  const ahorrado = $derived(suma(lista, (m) => m.monto));
  const meta = $derived(asignado(p, a));
  const esteMes = $derived(suma(delMes(p, mesActual()).filter((m) => m.apartadoId === a.id), (m) => m.monto));
  const falta = $derived(Math.max(0, meta - esteMes));
</script>

<Encabezado titulo="Ahorro" subtitulo={a.modo === "porcentaje" ? `Tu meta es el ${a.valor} % de tu salario.` : ""}>
  {#snippet acciones()}
    {#if abierto !== "meta"}<Boton onclick={() => (abierto = "meta")}>Cambiar meta</Boton>{/if}
    {#if abierto !== "apartar"}<Boton tipo="principal" icono="mas" onclick={() => (abierto = "apartar")}>Apartar ahorro</Boton>{/if}
  {/snippet}
</Encabezado>

{#if abierto === "meta"}
  <FormApartado {a} {hacer} cerrar={() => (abierto = null)} />
{:else if abierto === "apartar"}
  <FormMovimiento {p} {hacer} fijo boton="Apartar ahorro" inicial={{ tipo: "egreso", apartadoId: a.id, concepto: "Ahorro", monto: falta }} cerrar={() => (abierto = null)} />
{/if}

<section class="tarjeta" aria-label="Ahorro">
  <span class="meta">Has ahorrado</span>
  <strong class="grande">{pesos(ahorrado)}</strong>
  {#if meta}
    <div class="linea"><span>Este mes: {pesos(esteMes)} de {pesos(meta)}</span><span class="meta">{falta ? `Faltan ${pesos(falta)}` : "Meta cumplida"}</span></div>
    <Avance valor={Math.min(esteMes, meta)} de={meta} color="var(--acento)" nombre="Ahorro de este mes" />
  {:else}
    <p class="meta">Escribe tu salario en Resumen para calcular la meta del mes.</p>
  {/if}
</section>

{#if lista.length}
  <h2>Lo que has apartado</h2>
  <ListaMovimientos {p} {lista} {hacer} />
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--esp-2);
    padding: var(--esp-5);
  }
  .grande {
    font-size: var(--t-3xl);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }
  .linea {
    display: flex;
    justify-content: space-between;
    gap: var(--esp-3);
    margin-top: var(--esp-2);
  }
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  h2 {
    margin: var(--esp-6) 0 var(--esp-3);
    font-size: var(--t-l);
  }
</style>
