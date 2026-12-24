<script lang="ts">
  /** Barra de avance fina. Si se pasa del total se pinta en rojo. */
  let { valor, de, nombre, color = "var(--texto-2)" }: { valor: number; de: number; nombre: string; color?: string } = $props();
  const pasado = $derived(valor > de);
  const parte = $derived(de > 0 ? Math.min(100, Math.round((valor / de) * 100)) : valor > 0 ? 100 : 0);
</script>

<div class="barra" role="progressbar" aria-label={nombre} aria-valuemin="0" aria-valuemax="100" aria-valuenow={parte}>
  <span style:width="{parte}%" style:background={pasado ? "var(--peligro)" : color}></span>
</div>

<style>
  .barra {
    height: 6px;
    overflow: hidden;
    border-radius: 3px;
    background: var(--superficie-3);
  }
  span {
    display: block;
    height: 100%;
    border-radius: 3px;
  }
</style>
