<script lang="ts">
  import Boton from "./Boton.svelte";
  import Interruptor from "./Interruptor.svelte";
  import * as api from "../lib/api";
  import type { EstadoRaspberry } from "../lib/tipos";

  let e: EstadoRaspberry | null = $state(null);
  let buscando = $state(false);

  // Un error ya se muestra en la franja de aviso.
  const leer = () => api.estadoRaspberry().then((x) => (e = { ...x })).catch(() => {});
  leer();

  async function buscar() {
    buscando = true;
    try {
      await api.ponerseAlDia();
    } catch {
      // El motivo ya se muestra en la franja de aviso.
    } finally {
      buscando = false;
      await leer();
    }
  }
  const guardar = () => e && api.guardarAutomatico(e.automatico).catch(leer);
  const visto = () => api.vistoSinJuntar().then(leer, () => {});
</script>

{#if e?.configurada}
  <section>
    <h2>Raspberry</h2>
    <div class="grupo tarjeta">
      <div class="fila">
        <div>
          <span class="nombre">{e.sola ? "Trabajando desde la laptop" : "Conectada a la Raspberry"}</span>
          <span class="ayuda">
            {e.sola
              ? "No encontré la Raspberry. Lo que hagas aquí se le manda cuando vuelva la conexión."
              : "Ella revisa el correo y guarda tus datos. Aquí hay una copia."}
          </span>
        </div>
        <Boton icono="recargar" deshabilitado={buscando} onclick={buscar}>
          {buscando ? "Conectando…" : e.sola ? "Volver a buscarla" : "Actualizar"}
        </Boton>
      </div>
      <label class="fila">
        <div>
          <span class="nombre">Si no encuentro la Raspberry, trabajar desde la laptop</span>
          <span class="ayuda">Apagado, sin conexión solo puedes consultar.</span>
        </div>
        <Interruptor bind:activo={e.automatico} onchange={guardar} />
      </label>
      {#if e.sinJuntar.length}
        <div class="fila">
          <div>
            <span class="nombre">Revisa estos cambios</span>
            <span class="ayuda">Los hiciste sin conexión y no pude pasarlos a la Raspberry. Si aún te sirven, hazlos otra vez.</span>
            <ul>
              {#each e.sinJuntar as x}<li>{x}</li>{/each}
            </ul>
          </div>
          <Boton tipo="sutil" onclick={visto}>Entendido</Boton>
        </div>
      {/if}
    </div>
  </section>
{/if}

<style>
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .fila {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-4);
    min-height: 60px;
    padding: var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  .fila:first-child {
    border-top: 0;
  }
  .fila > div {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .nombre {
    font-weight: 500;
  }
  .ayuda {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  ul {
    margin: var(--esp-2) 0 0;
    padding-left: var(--esp-4);
    font-size: var(--t-s);
  }
</style>
