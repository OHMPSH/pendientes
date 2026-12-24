<script lang="ts">
  import Cargando from "./Cargando.svelte";
  import * as api from "../lib/api";
  import { Carga } from "../lib/carga.svelte";
  import type { CalendarioCuenta } from "../lib/tipos";
  import Interruptor from "./Interruptor.svelte";

  let lista: CalendarioCuenta[] = $state([]);
  let mensaje = $state("");
  const carga = new Carga(async () => {
    lista = await api.calendarios();
  });

  async function guardar(c: CalendarioCuenta, mostrado = false) {
    mensaje = "";
    try {
      await api.configurarCalendario(c.id, c.grupo, c.visible);
      if (mostrado && c.visible) mensaje = "Sus eventos aparecerán en la siguiente revisión.";
    } catch {
      // El error ya se muestra en la franja de aviso; se vuelve a lo guardado.
      await carga.leer();
    }
  }
</script>

<section>
    <h2>Calendarios</h2>
    <Cargando {carga} filas={3}>
    <div class="tarjeta">
      {#each lista as c (c.id)}
        <div class="fila">
          <div class="datos">
            <span class="nombre">{c.nombre}</span>
            <span class="ayuda">{c.cuenta}</span>
          </div>
          <select aria-label="Grupo de {c.nombre}" bind:value={c.grupo} onchange={() => guardar(c)}>
            <option value="personal">Personal</option>
            <option value="trabajo">Trabajo</option>
            <option value="postulaciones">Postulaciones</option>
          </select>
          <Interruptor etiqueta="Mostrar {c.nombre}" bind:activo={c.visible} onchange={() => guardar(c, true)} />
        </div>
      {:else}
        <p class="fila ayuda">Aparecerán después de la próxima revisión.</p>
      {/each}
    </div>
    </Cargando>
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
    gap: var(--esp-4);
    min-height: 60px;
    padding: var(--esp-3) var(--esp-4);
    border-top: 1px solid var(--borde);
  }
  .fila:first-child {
    border-top: 0;
  }
  .datos {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .nombre {
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ayuda {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  select {
    height: 34px;
    padding: 0 var(--esp-2);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
  }
  .mensaje {
    min-height: 1.45em;
    margin: var(--esp-2) 0 0 var(--esp-1);
    color: var(--exito);
    font-size: var(--t-s);
  }
</style>
