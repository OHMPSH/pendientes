<script lang="ts">
  /** Hasta tres horas para el resumen automático, en punto o y media, que es cuando corre el motor. */
  let { horas = $bindable(), alCambiar }: { horas: string[]; alCambiar: () => void } = $props();

  const OPCIONES = Array.from({ length: 33 }, (_, i) => {
    const h = 7 + Math.floor(i / 2);
    return `${String(h).padStart(2, "0")}:${i % 2 ? "30" : "00"}`;
  });
  const lugares = $state([0, 1, 2].map((i) => horas[i] ?? ""));

  function cambiar() {
    horas = [...new Set(lugares.filter(Boolean))].sort();
    alCambiar();
  }
</script>

<div class="fila">
  <div class="datos">
    <span class="nombre">Resumen automático</span>
    <span class="ayuda">Llega a esta computadora y al celular a estas horas.</span>
  </div>
  <div class="horas">
    {#each lugares as _, i (i)}
      <select aria-label="Hora {i + 1} del resumen" bind:value={lugares[i]} onchange={cambiar}>
        <option value="">No</option>
        {#each OPCIONES as h (h)}<option value={h}>{h.replace(/^0/, "")}</option>{/each}
      </select>
    {/each}
  </div>
</div>

<style>
  .fila {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--esp-4);
    min-height: 60px;
    padding: var(--esp-3) var(--esp-4);
  }
  .datos {
    display: flex;
    flex-direction: column;
  }
  .nombre {
    font-weight: 500;
  }
  .ayuda {
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  .horas {
    display: flex;
    flex: none;
    gap: var(--esp-2);
  }
  select {
    height: 34px;
    padding: 0 var(--esp-2);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: rgba(0, 0, 0, 0.22);
  }
</style>
