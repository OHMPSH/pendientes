<script lang="ts">
  import Encabezado from "../componentes/Encabezado.svelte";
  import Boton from "../componentes/Boton.svelte";
  import * as api from "../lib/api";
  import type { Ajustes } from "../lib/tipos";

  let a: Ajustes | null = $state(null);
  let revisando = $state(false);
  let mensaje = $state("");
  let mensajeCuenta = $state("");
  let conectando = $state(false);
  // Correo de la cuenta que pide confirmar antes de quitarse.
  let porQuitar = $state<string | null>(null);
  api.ajustes().then((x) => (a = { ...x }));

  async function recargarCuentas() {
    const x = await api.ajustes();
    if (a) a.cuentas = x.cuentas;
  }

  async function conectar() {
    conectando = true;
    mensajeCuenta = "Termina el inicio de sesión en tu navegador.";
    try {
      await api.conectarCuenta();
      await recargarCuentas();
      mensajeCuenta = "Cuenta conectada.";
    } catch {
      mensajeCuenta = "";
    } finally {
      conectando = false;
    }
  }

  async function quitar(correo: string) {
    porQuitar = null;
    try {
      await api.quitarCuenta(correo);
      await recargarCuentas();
      mensajeCuenta = "Cuenta quitada. Sus correos guardados se quedan.";
    } catch {
      // El error ya se muestra en la franja de aviso.
    }
  }

  async function revisar() {
    revisando = true;
    mensaje = "";
    try {
      await api.revisarAhora();
      mensaje = "Revisando tu correo. Lo nuevo aparecerá en unos segundos.";
    } finally {
      revisando = false;
    }
  }

  function guardar() {
    // Un error ya se muestra en la franja de aviso.
    if (a) api.guardarAjustes(a).catch(() => {});
  }
</script>

{#if a}
  <div class="pagina">
    <Encabezado titulo="Ajustes" />

    <section>
      <h2>Cuentas de correo</h2>
      <div class="grupo tarjeta">
        {#each a.cuentas as c (c.id)}
          <div class="fila">
            <div class="cuenta">
              <span class="inicial" style:background={c.color}>{c.nombre[0]}</span>
              <div><span class="nombre">{c.nombre}</span><span class="ayuda">{c.correo}</span></div>
            </div>
            {#if porQuitar === c.correo}
              <div class="acciones">
                <span class="ayuda">¿Quitar {c.nombre}? Sus correos guardados se quedan.</span>
                <Boton tipo="peligro" onclick={() => quitar(c.correo)}>Quitar</Boton>
                <Boton tipo="sutil" onclick={() => (porQuitar = null)}>Cancelar</Boton>
              </div>
            {:else}
              <div class="acciones">
                {#if c.sesion}
                  <span class="conectada">{c.trabajo ? "Trabajo, solo lectura" : "Conectada, solo lectura"}</span>
                {:else}
                  <span class="sin-sesion">Sin sesión</span>
                  <Boton deshabilitado={conectando} onclick={conectar}>Conectar de nuevo</Boton>
                {/if}
                {#if !c.trabajo}
                  <Boton tipo="sutil" onclick={() => (porQuitar = c.correo)}>Quitar</Boton>
                {/if}
              </div>
            {/if}
          </div>
        {/each}
        <div class="fila">
          <div><span class="nombre">Conectar otra cuenta de Gmail</span><span class="ayuda">Se abre el inicio de sesión de Google en tu navegador. Solo lectura.</span></div>
          <Boton icono="mas" deshabilitado={conectando} onclick={conectar}>{conectando ? "Esperando…" : "Conectar"}</Boton>
        </div>
      </div>
      <p class="mensaje" role="status">{mensajeCuenta}</p>
    </section>

    <section>
      <h2>Revisión</h2>
      <div class="grupo tarjeta">
        <div class="fila">
          <div><span class="nombre">Revisar ahora</span><span class="ayuda">El motor también revisa solo cada hora, de 7:00 a 23:00.</span></div>
          <Boton icono="recargar" deshabilitado={revisando} onclick={revisar}>{revisando ? "Revisando…" : "Revisar ahora"}</Boton>
        </div>
      </div>
      <p class="mensaje" role="status">{mensaje}</p>
    </section>

    <section>
      <h2>Excel</h2>
      <div class="grupo tarjeta">
        <div class="fila">
          <div><span class="nombre">Archivo</span><span class="ayuda ruta">{a.rutaExcel}</span></div>
          <Boton icono="excel" onclick={() => api.abrirExcel()}>Abrir Excel</Boton>
        </div>
      </div>
    </section>

    <section>
      <h2>Resumen y avisos</h2>
      <div class="grupo tarjeta">
        <label class="fila">
          <div><span class="nombre">Abrir el resumen del día a las</span><span class="ayuda">La app se abre sola en Hoy a esta hora.</span></div>
          <input type="time" bind:value={a.horaResumen} onchange={guardar} />
        </label>
        <div class="fila">
          <div>
            <span class="nombre">Avisos al celular (ntfy)</span>
            <span class="ayuda">{a.ntfyTema ? `Tema: ${a.ntfyTema}. Se cambia en config.toml.` : "Desactivado. Se configura en config.toml."}</span>
          </div>
        </div>
      </div>
    </section>

    <section>
      <h2>Sistema</h2>
      <div class="grupo tarjeta">
        <label class="fila">
          <div><span class="nombre">Abrir Pendientes al iniciar Windows</span><span class="ayuda">Arranca en la bandeja, sin abrir la ventana.</span></div>
          <input class="interruptor" type="checkbox" role="switch" bind:checked={a.arranqueWindows} onchange={guardar} />
        </label>
      </div>
    </section>
  </div>
{/if}

<style>
  .pagina {
    max-width: 760px;
    padding: var(--esp-6) var(--esp-6) var(--esp-7);
  }
  section {
    margin-bottom: var(--esp-5);
  }
  h2 {
    margin: 0 0 var(--esp-2) var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
    font-weight: 600;
  }
  .cuenta {
    display: flex !important;
    flex-direction: row !important;
    align-items: center;
    gap: var(--esp-3);
  }
  .cuenta div {
    display: flex;
    flex-direction: column;
  }
  .inicial {
    display: grid;
    place-items: center;
    flex: none;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    color: var(--sobre-acento);
    font-weight: 700;
  }
  .conectada {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .acciones {
    display: flex !important;
    flex-direction: row !important;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--esp-2);
  }
  .sin-sesion {
    padding: 2px var(--esp-2);
    border: 1px solid var(--acento-borde);
    border-radius: 999px;
    background: var(--acento-fondo);
    color: var(--acento-claro);
    font-size: var(--t-s);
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
  .ruta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  input[type="time"] {
    height: 34px;
    padding: 0 var(--esp-2);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
  }
  .interruptor {
    appearance: none;
    position: relative;
    flex: none;
    width: 42px;
    height: 24px;
    margin: 0;
    border-radius: 12px;
    background: var(--borde);
    cursor: pointer;
    transition: background var(--medio) var(--curva);
  }
  .interruptor::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
    transition: transform var(--medio) var(--curva);
  }
  .interruptor:checked {
    background: var(--exito);
  }
  .interruptor:checked::after {
    transform: translateX(18px);
  }
  .mensaje {
    min-height: 1.45em;
    margin: var(--esp-2) 0 0 var(--esp-1);
    color: var(--exito);
    font-size: var(--t-s);
  }
</style>
