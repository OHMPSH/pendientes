<script lang="ts">
  import * as api from "../lib/api";
  import type { Cuenta } from "../lib/tipos";

  let { cuentas }: { cuentas: Cuenta[] } = $props();
  const LUGARES = ["Primera", "Segunda", "Tercera", "Cuarta", "Quinta"];
  let mensaje = $state("");

  async function guardar(c: Cuenta, campo: HTMLSelectElement) {
    const posicion = campo.value === "" ? null : Number(campo.value);
    mensaje = "";
    try {
      await api.posicionGmail(c.correo, posicion);
      c.posicion = posicion;
      mensaje = "Guardado. Pruébalo con «Abrir en Gmail» en un correo.";
    } catch {
      // El error ya se muestra en la franja de aviso; se vuelve a lo guardado.
      campo.value = String(c.posicion ?? "");
    }
  }
</script>

<section>
  <h2>Abrir en Gmail</h2>
  <div class="tarjeta">
    <p class="fila ayuda">
      Elige en qué lugar sale cada cuenta en la lista de Google de tu navegador y sus correos se abrirán directo.
      Si un día se abre otra cuenta, el orden cambió: corrígelo aquí.
    </p>
    {#each cuentas as c (c.id)}
      <label class="fila">
        <span class="datos">
          <span class="nombre">{c.nombre}</span>
          <span class="ayuda">{c.correo}</span>
        </span>
        <select value={String(c.posicion ?? "")} onchange={(e) => guardar(c, e.currentTarget)}>
          <option value="">Preguntar cada vez</option>
          {#each LUGARES as lugar, i (i)}
            <option value={String(i)}>{lugar} de la lista</option>
          {/each}
        </select>
      </label>
    {/each}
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
  p.fila {
    margin: 0;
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
