<script lang="ts">
  /** Una medida en el tiempo. Donde faltan muestras la línea se corta, no se inventa. */
  import { horaDe } from "../lib/texto";

  export interface PuntoGrafica {
    hora: string;
    valor: number | null;
  }
  let {
    titulo,
    unidad,
    datos,
    decimales = 0,
    alto = 180,
    desdeCero = false,
  }: { titulo: string; unidad: string; datos: PuntoGrafica[]; decimales?: number; alto?: number; desdeCero?: boolean } = $props();

  /** Las muestras son cada 5 minutos: con más de 11 falta al menos una. */
  const HUECO = 11 * 60_000;
  const M = { arriba: 10, derecha: 12, abajo: 22, izquierda: 46 };

  let ancho = $state(600);
  let sobre: number | null = $state(null);

  const puntos = $derived(
    datos.flatMap((d) => (d.valor === null ? [] : [{ hora: d.hora, t: new Date(d.hora).getTime(), v: d.valor }])),
  );
  const escala = $derived.by(() => {
    const vs = puntos.map((p) => p.v);
    const max = Math.max(...vs);
    const min = desdeCero ? 0 : Math.min(...vs);
    const tosco = Math.max(max - min, desdeCero ? 1 : 4) / 3;
    const base = 10 ** Math.floor(Math.log10(tosco));
    const paso = [1, 2, 5, 10].map((x) => x * base).find((x) => x >= tosco)!;
    const abajo = Math.floor(min / paso) * paso;
    const arriba = Math.max(Math.ceil(max / paso) * paso, abajo + paso);
    return { abajo, arriba, marcas: Array.from({ length: Math.round((arriba - abajo) / paso) + 1 }, (_, i) => abajo + i * paso), paso };
  });
  const t0 = $derived(puntos[0]?.t ?? 0);
  const t1 = $derived(Math.max(puntos.at(-1)?.t ?? 1, t0 + 60_000));
  const x = (t: number) => M.izquierda + ((t - t0) / (t1 - t0)) * (ancho - M.izquierda - M.derecha);
  const y = (v: number) => alto - M.abajo - ((v - escala.abajo) / (escala.arriba - escala.abajo)) * (alto - M.arriba - M.abajo);
  const linea = $derived(
    puntos.map((p, i) => `${i === 0 || p.t - puntos[i - 1].t > HUECO ? "M" : "L"}${x(p.t).toFixed(1)} ${y(p.v).toFixed(1)}`).join(""),
  );
  // De 2 a 6 horas en el eje, según lo que quepa.
  const horas = $derived.by(() => {
    const n = Math.max(2, Math.min(6, Math.floor(ancho / 130)));
    return Array.from({ length: n }, (_, i) => t0 + ((t1 - t0) * i) / (n - 1));
  });
  const fijo = (v: number) => v.toLocaleString("es-MX", { minimumFractionDigits: decimales, maximumFractionDigits: decimales });
  const marca = (v: number) => v.toLocaleString("es-MX", { maximumFractionDigits: escala.paso < 1 ? 1 : 0 });
  const ultimo = $derived(puntos.at(-1));
  const elegido = $derived(sobre === null ? null : (puntos[sobre] ?? null));

  function mover(e: PointerEvent) {
    const px = e.clientX - (e.currentTarget as Element).getBoundingClientRect().left;
    let mejor = 0;
    puntos.forEach((p, i) => {
      if (Math.abs(x(p.t) - px) < Math.abs(x(puntos[mejor].t) - px)) mejor = i;
    });
    sobre = mejor;
  }
  function tecla(e: KeyboardEvent) {
    const paso = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    sobre = Math.min(puntos.length - 1, Math.max(0, (sobre ?? puntos.length - 1) + paso));
  }
</script>

<figure class="tarjeta">
  <figcaption>
    <span>{titulo}</span>
    <span class="lectura" aria-live="polite">
      {#if elegido}
        <strong>{fijo(elegido.v)} {unidad}</strong> a las {horaDe(elegido.hora)}
      {:else if puntos.length}
        De {fijo(Math.min(...puntos.map((p) => p.v)))} a {fijo(Math.max(...puntos.map((p) => p.v)))} {unidad}
      {/if}
    </span>
  </figcaption>
  {#if puntos.length > 1}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="lienzo"
      bind:clientWidth={ancho}
      role="group"
      aria-label="{titulo}: usa las flechas para recorrer las muestras"
      tabindex="0"
      onpointermove={mover}
      onpointerleave={() => (sobre = null)}
      onblur={() => (sobre = null)}
      onkeydown={tecla}
    >
      <svg width={ancho} height={alto} aria-hidden="true">
        {#each escala.marcas as v (v)}
          <line class="guia" x1={M.izquierda} x2={ancho - M.derecha} y1={y(v)} y2={y(v)} />
          <text x={M.izquierda - 8} y={y(v) + 4} text-anchor="end">{marca(v)}</text>
        {/each}
        {#each horas as h, i (i)}
          <text x={x(h)} y={alto - 4} text-anchor={i === 0 ? "start" : i === horas.length - 1 ? "end" : "middle"}>
            {horaDe(new Date(h).toISOString())}
          </text>
        {/each}
        <path d={linea} />
        {#if elegido}
          <line class="cruz" x1={x(elegido.t)} x2={x(elegido.t)} y1={M.arriba} y2={alto - M.abajo} />
          <circle cx={x(elegido.t)} cy={y(elegido.v)} r="4.5" />
        {:else if ultimo}
          <circle cx={x(ultimo.t)} cy={y(ultimo.v)} r="4" />
        {/if}
      </svg>
    </div>
  {:else}
    <p>Aún no hay muestras suficientes.</p>
  {/if}
</figure>

<style>
  figure {
    margin: 0;
    padding: var(--esp-4);
  }
  figcaption {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 var(--esp-3);
    margin-bottom: var(--esp-2);
    font-weight: 500;
  }
  .lectura,
  p {
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }
  .lectura strong {
    color: var(--texto);
  }
  .lienzo {
    overflow: hidden;
    border-radius: var(--radio-control);
  }
  svg {
    display: block;
  }
  text {
    fill: var(--texto-2);
    font-size: var(--t-xs);
    font-variant-numeric: tabular-nums;
  }
  .guia {
    stroke: var(--borde);
  }
  .cruz {
    stroke: var(--borde-control);
  }
  path {
    fill: none;
    stroke: var(--acento);
    stroke-width: 2;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  circle {
    fill: var(--acento);
    stroke: var(--tarjeta);
    stroke-width: 2;
  }
</style>
