<script lang="ts">
  import Avance from "../componentes/Avance.svelte";
  import Boton from "../componentes/Boton.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import FormApartado from "../componentes/FormApartado.svelte";
  import FormMovimiento from "../componentes/FormMovimiento.svelte";
  import FormSalario from "../componentes/FormSalario.svelte";
  import MenuMas from "../componentes/MenuMas.svelte";
  import * as api from "../lib/api";
  import { confirmar } from "../lib/confirmar.svelte";
  import {
    asignado,
    delMes,
    mesActual,
    mesLargo,
    pesos,
    proximoPago,
    salarioMensual,
    saldo,
    suma,
    tono,
    total,
    type Apartado,
    type Hacer,
    type Presupuesto,
  } from "../lib/presupuesto";
  import { cuandoVence, diasHasta } from "../lib/texto";

  let { p, hacer, ir }: { p: Presupuesto; hacer: Hacer; ir: (v: string) => void } = $props();

  let abierto: "salario" | "apartado" | "movimiento" | null = $state(null);
  let editando: number | null = $state(null);

  const mes = mesActual();
  const movs = $derived(delMes(p, mes));
  const ingresos = $derived(total(movs, "ingreso"));
  const egresos = $derived(total(movs, "egreso"));
  const salario = $derived(salarioMensual(p));
  const partes = $derived(
    p.apartados.map((a, i) => ({
      a,
      color: tono(i),
      toca: asignado(p, a),
      usado: suma(movs.filter((m) => m.apartadoId === a.id), (m) => m.monto),
    })),
  );
  const repartido = $derived(suma(partes, (x) => x.toca));
  const libre = $derived(salario - repartido);
  // Con más repartido que salario, la barra se llena con lo repartido.
  const base = $derived(Math.max(salario, repartido));

  const cobros = $derived(
    [
      ...p.suscripciones.map((s) => ({ clave: `s${s.id}`, nombre: s.nombre, monto: s.monto, dia: s.proximo, cancelar: s.cancelar, vista: "suscripciones" })),
      ...p.deudas
        .filter((d) => d.dia && saldo(p, d) > 0)
        .map((d) => ({ clave: `d${d.id}`, nombre: d.nombre, monto: Math.min(d.pago || saldo(p, d), saldo(p, d)), dia: proximoPago(d.dia!), cancelar: false, vista: "deudas" })),
    ]
      .filter((c) => diasHasta(c.dia) <= 31)
      .sort((a, b) => a.dia.localeCompare(b.dia)),
  );

  function explica(a: Apartado): string {
    if (a.modo === "porcentaje") return `${a.valor} % de tu salario`;
    if (a.modo === "monto") return "Cantidad fija al mes";
    return a.clase === "deudas" ? "Suma de tus pagos al mes" : "Suma de tus suscripciones al mes";
  }
  async function eliminar(a: Apartado) {
    const si = await confirmar({
      titulo: "¿Eliminar apartado?",
      texto: `Se eliminará «${a.nombre}». Sus movimientos se quedan en el historial, sin apartado.`,
      boton: "Eliminar",
    });
    if (si) await hacer(api.eliminarApartado(a.id!));
  }
</script>

<Encabezado titulo="Presupuesto" subtitulo={mesLargo(mes)}>
  {#snippet acciones()}
    {#if p.salario && abierto !== "movimiento"}
      <Boton tipo="principal" icono="mas" onclick={() => (abierto = "movimiento")}>Nuevo movimiento</Boton>
    {/if}
  {/snippet}
</Encabezado>

{#if abierto === "movimiento"}<FormMovimiento {p} {hacer} cerrar={() => (abierto = null)} />{/if}

{#if !p.salario || abierto === "salario"}
  {#if !p.salario}<p class="guia">Escribe cuánto recibes y la app lo reparte: 20 % a tu ahorro y el resto en los apartados que tú decidas.</p>{/if}
  <FormSalario {p} {hacer} cerrar={p.salario ? () => (abierto = null) : undefined} />
{/if}

{#if p.salario}
  <section class="tarjeta reparto" aria-label="Reparto del salario">
    <div class="cifras">
      <div>
        <span class="meta">{libre < 0 ? "Repartiste de más" : "Sin repartir"}</span>
        <strong class="grande" class:mal={libre < 0}>{pesos(Math.abs(libre))}</strong>
        <span class="meta">de {pesos(salario)} de salario al mes</span>
      </div>
      {#if abierto !== "salario"}<Boton onclick={() => (abierto = "salario")}>Cambiar salario</Boton>{/if}
    </div>
    <div class="franja" aria-hidden="true">
      {#each partes.filter((x) => x.toca) as x (x.a.id)}<span style:width="{(x.toca / base) * 100}%" style:background={x.color}></span>{/each}
    </div>
  </section>

  <dl class="mes">
    <div class="tarjeta"><dt>Ingresos del mes</dt><dd>{pesos(ingresos)}</dd></div>
    <div class="tarjeta"><dt>Egresos del mes</dt><dd>{pesos(egresos)}</dd></div>
    <div class="tarjeta"><dt>Diferencia</dt><dd class:mal={ingresos < egresos}>{ingresos < egresos ? "−" : ""}{pesos(Math.abs(ingresos - egresos))}</dd></div>
  </dl>
{/if}

<div class="titulo">
  <h2>Apartados</h2>
  {#if abierto !== "apartado"}<Boton icono="mas" onclick={() => (abierto = "apartado")}>Nuevo apartado</Boton>{/if}
</div>
{#if abierto === "apartado"}<FormApartado {hacer} cerrar={() => (abierto = null)} />{/if}
<ul class="tarjeta">
  {#each partes as x (x.a.id)}
    {#if editando === x.a.id}
      <li class="edicion"><FormApartado a={x.a} {hacer} cerrar={() => (editando = null)} /></li>
    {:else}
      <li>
        <span class="punto" style:background={x.color}></span>
        <div class="cuerpo">
          <div class="linea">
            <span class="nombre">{x.a.nombre}</span>
            <span class="cantidad">{pesos(x.usado)} <span class="meta">de {pesos(x.toca)}</span></span>
          </div>
          <Avance valor={x.a.clase === "ahorro" ? Math.min(x.usado, x.toca) : x.usado} de={x.toca} color={x.color} nombre="{x.a.nombre}: usado este mes" />
          <div class="linea meta">
            <span>{explica(x.a)}</span>
            {#if x.a.clase === "ahorro"}
              <span>{!x.toca ? "Sin meta" : x.usado >= x.toca ? "Meta del mes cumplida" : `Faltan ${pesos(x.toca - x.usado)}`}</span>
            {:else if x.usado > x.toca}
              <span class="mal">Te pasaste {pesos(x.usado - x.toca)}</span>
            {:else}
              <span>Quedan {pesos(x.toca - x.usado)}</span>
            {/if}
          </div>
        </div>
        {#if x.a.clase === "gasto"}
          <MenuMas de={x.a.nombre} editar={() => (editando = x.a.id)} eliminar={() => eliminar(x.a)} />
        {:else}
          <Boton tipo="sutil" onclick={() => (editando = x.a.id)}>Editar</Boton>
        {/if}
      </li>
    {/if}
  {/each}
</ul>

<div class="titulo"><h2>Próximos cobros</h2></div>
{#if cobros.length}
  <ul class="tarjeta">
    {#each cobros as c (c.clave)}
      {@const v = cuandoVence(c.dia)}
      <li>
        <button class="cobro" onclick={() => ir(c.vista)}>
          <span class="nombre">{c.nombre}{#if c.cancelar}<span class="meta">, por cancelar</span>{/if}</span>
          <span class="meta" class:mal={v.tarde}>{v.texto}</span>
          <span class="cantidad">{pesos(c.monto)}</span>
        </button>
      </li>
    {/each}
  </ul>
{:else}
  <p class="vacio">No hay cobros en los próximos 31 días.</p>
{/if}

<style>
  .guia {
    max-width: 60ch;
    margin-bottom: var(--esp-4);
    color: var(--texto-2);
  }
  .reparto {
    padding: var(--esp-5);
  }
  .cifras {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--esp-4);
  }
  .cifras > div {
    display: flex;
    flex-direction: column;
  }
  .grande {
    font-size: var(--t-3xl);
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.03em;
    line-height: 1.15;
  }
  .franja {
    display: flex;
    gap: 2px;
    height: 12px;
    margin-top: var(--esp-4);
    overflow: hidden;
    border-radius: 6px;
    background: var(--superficie-3);
  }
  .mes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--esp-3);
    margin: var(--esp-3) 0 0;
  }
  .mes div {
    padding: var(--esp-4);
  }
  dt,
  .meta {
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 400;
  }
  dd {
    margin: var(--esp-1) 0 0;
    font-size: var(--t-xl);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .titulo {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 36px;
    margin: var(--esp-6) 0 var(--esp-3);
  }
  h2 {
    font-size: var(--t-l);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    padding: var(--esp-3) var(--esp-3) var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  li:has(.cobro) {
    padding: 0;
  }
  .edicion :global(form) {
    flex: 1;
    margin: 0;
  }
  .punto {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1;
    min-width: 0;
  }
  .linea {
    display: flex;
    justify-content: space-between;
    gap: var(--esp-3);
  }
  .nombre {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .cantidad {
    flex: none;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .cobro {
    display: flex;
    align-items: center;
    gap: var(--esp-4);
    width: 100%;
    min-height: 52px;
    padding: 0 var(--esp-4);
    border: 0;
    background: none;
    text-align: left;
  }
  .cobro:hover {
    background: var(--superficie);
  }
  .cobro .nombre {
    flex: 1;
  }
  .cobro .cantidad {
    min-width: 88px;
    text-align: right;
  }
  .mal {
    color: var(--peligro);
  }
</style>
