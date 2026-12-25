<script lang="ts">
  import Boton from "./Boton.svelte";
  import * as api from "../lib/api";
  import type { EstadoClaude } from "../lib/tipos";

  let estado: EstadoClaude | null = $state(null);
  let conectando = $state(false);
  let mensaje = $state("");

  const leer = () => api.estadoClaude().then((e) => (estado = e)).catch(() => {});
  leer();

  async function conectar() {
    conectando = true;
    mensaje = "Si se abre tu navegador, termina ahí el inicio de sesión de Claude.";
    try {
      await api.conectarClaude();
      mensaje = "Listo. El próximo resumen lo redacta Claude.";
    } catch {
      // El motivo ya se muestra en la franja de aviso.
      mensaje = "";
    } finally {
      conectando = false;
      await leer();
    }
  }
  async function desconectar() {
    try {
      await api.desconectarClaude();
      mensaje = "Claude ya no recibe tus datos. El resumen se sigue haciendo por reglas.";
    } catch {
      return;
    }
    await leer();
  }
</script>

<section>
  <h2>Resumen con Claude</h2>
  <div class="grupo tarjeta">
    <div class="fila">
      <div>
        <span class="nombre">{estado === "conectado" ? "Claude redacta tu resumen" : "Que Claude redacte tu resumen"}</span>
        <span class="ayuda">
          {#if estado === "no_instalado"}
            Primero instala Claude Code en la computadora que hace tu resumen.
          {:else}
            Usa el modelo más económico con tu plan de Claude, sin cobro aparte. Le manda tus pendientes, tu agenda, los
            nombres de tus pagos y tus correos de los últimos 2 días. No le manda montos de tu presupuesto ni correos con códigos.
          {/if}
        </span>
      </div>
      {#if estado === "conectado"}
        <Boton tipo="sutil" onclick={desconectar}>Desconectar</Boton>
      {:else if estado === "desconectado"}
        <Boton deshabilitado={conectando} onclick={conectar}>{conectando ? "Esperando…" : "Conectar Claude"}</Boton>
      {/if}
    </div>
  </div>
  <p class="mensaje" role="status">{mensaje}</p>
</section>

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
  .mensaje {
    min-height: 1.45em;
    margin: var(--esp-2) 0 0 var(--esp-1);
    color: var(--exito);
    font-size: var(--t-s);
  }
</style>
