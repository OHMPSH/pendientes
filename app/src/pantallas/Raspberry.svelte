<script lang="ts">
  import Boton from "../componentes/Boton.svelte";
  import Cargando from "../componentes/Cargando.svelte";
  import Encabezado from "../componentes/Encabezado.svelte";
  import Fallas from "../componentes/Fallas.svelte";
  import GraficaLinea from "../componentes/GraficaLinea.svelte";
  import * as api from "../lib/api";
  import { Carga } from "../lib/carga.svelte";
  import { alertas, atraso, esDeHoy, secciones } from "../lib/monitoreo";
  import { corta, horaDe } from "../lib/texto";
  import type { Falla, Monitoreo } from "../lib/tipos";

  let { alCambiar }: { alCambiar: () => void } = $props();

  let fallas = $state<Falla[]>([]);
  let m = $state<Monitoreo | null>(null);
  let leyendo = $state(false);
  const carga = new Carga(async () => {
    leyendo = true;
    try {
      fallas = await api.fallasRaspberry();
      m = await api.monitoreo();
    } finally {
      leyendo = false;
    }
  });
  async function vistas() {
    fallas = await api.fallasRaspberry();
    alCambiar();
  }
  // Ella anota cada 5 minutos.
  $effect(() => {
    const cada = setInterval(carga.leer, 5 * 60_000);
    return () => clearInterval(cada);
  });

  const u = $derived(m?.muestras.at(-1));
  const avisos = $derived(m ? alertas(m) : []);
  const r = $derived(m?.reporte ? secciones(m.reporte) : null);
  const problemas = $derived(r?.lista.find((s) => s.titulo === "Problemas")?.renglones.filter((x) => x !== "Ninguno") ?? []);
  // «Problemas» va arriba y «Eventos» abajo, plegado.
  const detalle = $derived(r?.lista.filter((s) => s.titulo !== "Problemas" && s.titulo !== "Eventos") ?? []);
  const hoy = $derived(!!m && !!r && esDeHoy(r.titulo, m.ahora));
  const serie = (campo: "temperatura" | "procesador" | "memoria") => (m?.muestras ?? []).map((x) => ({ hora: x.hora, valor: x[campo] }));
  const num = (n: number, dec = 0) => n.toLocaleString("es-MX", { minimumFractionDigits: dec, maximumFractionDigits: dec });
  const encendida = (h: number) => (h < 1 ? `${Math.round(h * 60)} min` : h < 48 ? `${num(h, 1)} h` : `${Math.floor(h / 24)} días`);
</script>

<div class="pagina">
  <Encabezado titulo="Raspberry" subtitulo={u ? `Última muestra: ${corta(u.hora)}, ${horaDe(u.hora)}` : undefined}>
    {#snippet acciones()}
      <Boton icono="recargar" deshabilitado={leyendo} onclick={carga.leer}>{leyendo ? "Leyendo…" : "Actualizar"}</Boton>
    {/snippet}
  </Encabezado>

  <Fallas {fallas} alVer={vistas} />

  <Cargando {carga} filas={3} alto={120}>
    {#if !m}
      <section class="tarjeta vacio" role="status">
        <h2>No encuentro la Raspberry</h2>
        <p>Está apagada, sin internet o en otra red. Su reporte sigue guardado en ella y aquí aparecerá cuando vuelva la conexión.</p>
      </section>
    {:else if !u}
      <section class="tarjeta vacio" role="status">
        <h2>Todavía no hay registro</h2>
        <p>La Raspberry contesta, pero no encontré sus muestras en la carpeta «monitoreo».</p>
      </section>
    {:else}
      {#if avisos.length}
        <ul class="alertas" role="alert">
          {#each avisos as x (x)}<li>{x}</li>{/each}
        </ul>
      {/if}
      <dl class="ahora">
        <div class="tarjeta"><dt>Temperatura</dt><dd>{num(u.temperatura, 1)}<small>°C</small></dd></div>
        <div class="tarjeta"><dt>Procesador</dt><dd>{u.procesador === null ? "—" : num(u.procesador, 1)}<small>%</small></dd></div>
        <div class="tarjeta"><dt>Memoria usada</dt><dd>{num(u.memoria)}<small>MB</small></dd></div>
        <div class="tarjeta"><dt>Ventilador</dt><dd>{u.ventilador === null ? "—" : num(u.ventilador)}<small>rpm</small></dd></div>
        <div class="tarjeta"><dt>Disco libre</dt><dd>{num(u.discoLibre / 1024, 1)}<small>GB</small></dd></div>
        <div class="tarjeta"><dt>Encendida</dt><dd>{encendida(u.encendidaHoras)}</dd></div>
      </dl>

      {#if m.revisado}
        <p class="ayuda servicios">Servicios revisados a las {horaDe(m.revisado)}{fallas.some((f) => !f.hasta) ? "" : ", todos activos"}</p>
      {/if}

      <section>
        <h2>{r && hoy ? "Reporte de la noche" : r ? "Último reporte" : "Reporte de la noche"}</h2>
        {#if r}
          <div class="tarjeta reporte">
            <p class="estado" class:mal={problemas.length}>
              {problemas.length ? (problemas.length === 1 ? "1 punto por revisar" : `${problemas.length} puntos por revisar`) : "Noche normal, sin problemas"}
            </p>
            {#if problemas.length}
              <ul class="problemas">{#each problemas as x, i (i)}<li>{x}</li>{/each}</ul>
            {/if}
            <p class="ayuda">{r.titulo.replace("Reporte de la Raspberry, ", "Escrito el ")}. {r.periodo}</p>
            <div class="partes">
              {#each detalle as s (s.titulo)}
                <div>
                  <h3>{s.titulo}</h3>
                  <ul>{#each s.renglones as x, i (i)}<li>{x}</li>{/each}</ul>
                </div>
              {/each}
            </div>
          </div>
        {:else}
          <p class="tarjeta reporte ayuda">El reporte se escribe a las 8:50 de la mañana. Mientras, aquí está lo registrado hasta ahora.</p>
        {/if}
      </section>

      <section>
        <h2>{m.muestras.length >= 288 ? "Últimas 24 horas" : `Desde las ${horaDe(m.muestras[0].hora)}`}</h2>
        <div class="graficas">
          <div class="ancha"><GraficaLinea titulo="Temperatura" unidad="°C" decimales={1} datos={serie("temperatura")} alto={200} /></div>
          <GraficaLinea titulo="Procesador" unidad="%" decimales={1} datos={serie("procesador")} alto={150} desdeCero />
          <GraficaLinea titulo="Memoria usada" unidad="MB" datos={serie("memoria")} alto={150} desdeCero />
        </div>
      </section>

      <details>
        <summary>Muestras en tabla ({m.muestras.length})</summary>
        <div class="tabla tarjeta">
          <table>
            <thead><tr><th>Hora</th><th>°C</th><th>Procesador %</th><th>Memoria MB</th><th>Ventilador</th></tr></thead>
            <tbody>
              {#each [...m.muestras].reverse() as x (x.hora)}
                <tr><td>{corta(x.hora)}, {horaDe(x.hora)}</td><td>{num(x.temperatura, 1)}</td><td>{x.procesador === null ? "—" : num(x.procesador, 1)}</td><td>{num(x.memoria)}</td><td>{x.ventilador === null ? "—" : num(x.ventilador)}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </details>
      {#if m.eventos.length}
        <details>
          <summary>Eventos ({m.eventos.length})</summary>
          <ul class="eventos tarjeta">
            {#each [...m.eventos].reverse() as e, i (i)}<li><time>{corta(e.hora)}, {horaDe(e.hora)}</time><span>{e.texto}</span></li>{/each}
          </ul>
        </details>
      {/if}
      {#if atraso(m) <= 11}<p class="ayuda pie">Se actualiza cada 5 minutos mientras esta pantalla está abierta.</p>{/if}
    {/if}
  </Cargando>
</div>

<style>
  .pagina {
    max-width: 1040px;
    padding: var(--arriba) var(--esp-6) var(--esp-7);
  }
  section,
  .ahora,
  .alertas {
    margin: 0 0 var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .vacio {
    padding: var(--esp-5);
  }
  .vacio h2 {
    margin: 0 0 var(--esp-2);
    color: var(--texto);
    font-size: var(--t-l);
  }
  .vacio p,
  .ayuda {
    color: var(--texto-2);
  }
  .ayuda {
    font-size: var(--t-s);
  }
  .servicios {
    margin: 0 0 var(--esp-5) var(--esp-1);
  }
  .alertas {
    padding: var(--esp-3) var(--esp-4) var(--esp-3) var(--esp-6);
    border: 1px solid var(--peligro);
    border-radius: var(--radio-control);
  }
  .ahora {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--esp-3);
  }
  .ahora div {
    padding: var(--esp-3) var(--esp-4);
  }
  dt {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  dd {
    margin: 0;
    font-size: var(--t-xl);
    font-weight: 600;
    white-space: nowrap;
  }
  small {
    margin-left: 3px;
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 400;
  }
  .reporte {
    padding: var(--esp-4) var(--esp-5);
  }
  .estado {
    font-size: var(--t-l);
    font-weight: 600;
  }
  .estado.mal {
    color: var(--acento);
  }
  .problemas {
    margin: var(--esp-2) 0 var(--esp-3);
    padding-left: var(--esp-4);
  }
  .partes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--esp-4) var(--esp-5);
    margin-top: var(--esp-4);
  }
  h3 {
    margin-bottom: var(--esp-1);
    font-size: var(--t-m);
  }
  .partes ul {
    margin: 0;
    padding: 0;
    color: var(--texto-2);
    font-size: var(--t-s);
    list-style: none;
  }
  .partes li + li {
    margin-top: var(--esp-1);
  }
  .graficas {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--esp-3);
  }
  .ancha {
    grid-column: 1 / -1;
  }
  @media (max-width: 1080px) {
    .ahora {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  @media (max-width: 860px) {
    .graficas {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  details {
    margin-bottom: var(--esp-3);
  }
  summary {
    padding: var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    cursor: pointer;
  }
  .tabla,
  .eventos {
    max-height: 360px;
    overflow: auto;
    font-size: var(--t-s);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--esp-1) var(--esp-4);
    text-align: right;
  }
  th:first-child,
  td:first-child {
    text-align: left;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--tarjeta-2);
    font-weight: 500;
  }
  .eventos {
    margin: 0;
    padding: var(--esp-3) var(--esp-4);
    list-style: none;
  }
  .eventos li {
    display: grid;
    grid-template-columns: 130px 1fr;
    gap: var(--esp-3);
    padding: var(--esp-1) 0;
  }
  time {
    color: var(--texto-2);
    font-variant-numeric: tabular-nums;
  }
  .pie {
    margin-left: var(--esp-1);
  }
</style>
