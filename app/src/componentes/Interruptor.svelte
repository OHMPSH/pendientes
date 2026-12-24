<script lang="ts">
  let {
    activo = $bindable(),
    onchange,
    etiqueta,
  }: { activo: boolean; onchange?: () => void; etiqueta?: string } = $props();
</script>

<input class="interruptor" type="checkbox" role="switch" aria-label={etiqueta} bind:checked={activo} {onchange} />

<style>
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
    background: var(--sobre-acento);
    transform: translateX(18px);
  }
</style>
