<script lang="ts">
  import ChipEstado from "./ChipEstado.svelte";
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import { relativa, separarRemitente } from "../lib/texto";
  import type { Revision, Sugerencia } from "../lib/tipos";

  let {
    r,
    asignar,
    descartar,
  }: {
    r: Revision;
    asignar: (fila: number) => Promise<void>;
    descartar: () => Promise<void>;
  } = $props();

  const cierre = $derived(r.estado === "Finalizado" || r.estado === "Rechazado");
  // Un cierre pide confirmar mostrando lo que se escribirá en el Excel.
  let confirmando: Sugerencia | null = $state(null);
  let ocupado = $state(false);
  let error = $state("");

  async function quitar() {
    ocupado = true;
    try {
      await descartar();
    } catch {
      // El error ya se muestra en la franja de aviso.
    } finally {
      // Con «Deshacer» inmediato, la misma tarjeta vuelve antes de terminar de irse.
      ocupado = false;
    }
  }

  const nota = $derived(
    `[${new Date(r.fecha).toLocaleDateString("es-MX", { day: "numeric", month: "short" }).replace(".", "")}] ${r.remitente}: ${r.asunto}`,
  );

  async function elegir(s: Sugerencia) {
    if (cierre && confirmando?.fila !== s.fila) {
      confirmando = s;
      return;
    }
    ocupado = true;
    error = "";
    try {
      await asignar(s.fila);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      ocupado = false;
    }
  }
</script>

<article>
  <header>
    <span class="remitente">{separarRemitente(r.remitente).nombre}</span>
    <span class="fecha">{relativa(r.fecha)}</span>
  </header>
  <h3><button class="asunto" title="Abrir en Gmail" onclick={() => api.abrirCorreo(r.id).catch(() => {})}>{r.asunto}</button></h3>
  <p class="efecto">
    {#if r.estado}Este correo indica <ChipEstado estado={r.estado} />{:else}Este correo solo informa, no cambia el estado.{/if}
    <span class="motivo">
      {r.motivo === "sin_coincidencia" ? "No encontré la vacante en tu Excel." : "No sé con certeza de qué vacante es."}
    </span>
  </p>

  {#if r.sugerencias.length}
    <ul>
      {#each r.sugerencias as s (s.fila)}
        <li class:confirmando={confirmando?.fila === s.fila}>
          <div class="cuerpo">
            <span class="puesto">{s.puesto}</span>
            <span class="detalle">{s.empresa}, fila {s.fila}</span>
          </div>
          <ChipEstado estado={s.estado} />
          {#if !s.activa}
            <span class="cerrada">Cerrada</span>
          {:else}
            <Boton tipo={confirmando?.fila === s.fila ? "principal" : "normal"} deshabilitado={ocupado} onclick={() => elegir(s)}>
              {confirmando?.fila === s.fila ? "Confirmar" : "Es esta"}
            </Boton>
          {/if}
        </li>
        {#if confirmando?.fila === s.fila}
          <li class="aviso">
            Se escribirá en tu Excel, fila {s.fila}: «¿Sigue activa?» = No, Estado = {r.estado}, y en Notas se agrega
            <q>{nota}</q>.
            <Boton tipo="sutil" onclick={() => (confirmando = null)}>Cancelar</Boton>
          </li>
        {/if}
      {/each}
    </ul>
  {:else}
    <p class="sin">Ninguna fila se parece. Si quieres darle seguimiento, agrégala a tu Excel; si no, descártalo.</p>
  {/if}

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <footer>
    <Boton tipo="sutil" deshabilitado={ocupado} onclick={quitar}>Descartar</Boton>
  </footer>
</article>

<style>
  article {
    padding: var(--esp-4) var(--esp-5);
    border: 1px solid var(--borde);
    border-radius: var(--radio-panel);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.06), rgba(255, 255, 255, 0.025));
    box-shadow: var(--sombra);
  }
  header {
    display: flex;
    justify-content: space-between;
    color: var(--texto-3);
    font-size: var(--t-s);
  }
  .asunto {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
  }
  .asunto:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .remitente {
    font-weight: 600;
    color: var(--texto-2);
  }
  h3 {
    margin: var(--esp-1) 0 var(--esp-2);
    font-size: var(--t-l);
    font-weight: 600;
    max-width: 75ch;
  }
  .efecto {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--esp-2);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .motivo {
    color: var(--texto-3);
  }
  ul {
    margin: var(--esp-3) 0 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    padding: var(--esp-2) var(--esp-3);
    border-top: 1px solid var(--borde);
  }
  li:first-child {
    border-top: 0;
  }
  li.confirmando {
    background: var(--acento-fondo);
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .puesto {
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .detalle {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .cerrada {
    width: 82px;
    color: var(--texto-3);
    font-size: var(--t-s);
    text-align: center;
  }
  .aviso {
    display: block;
    background: var(--acento-fondo);
    color: var(--texto-2);
    font-size: var(--t-s);
    border-top: 0;
  }
  .aviso q {
    color: var(--texto);
  }
  .sin {
    margin-top: var(--esp-3);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .error {
    margin-top: var(--esp-2);
    color: var(--peligro);
    font-size: var(--t-s);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    margin-top: var(--esp-2);
  }
</style>
