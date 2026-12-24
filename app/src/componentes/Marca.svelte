<script lang="ts">
  /** Círculo para marcar como hecho, con palomita que se dibuja. */
  let {
    hecho,
    color = "var(--tinte)",
    etiqueta,
    tam = 22,
    alCambiar,
  }: { hecho: boolean; color?: string; etiqueta: string; tam?: number; alCambiar: () => void } = $props();
</script>

<button
  class="marca"
  class:hecho
  role="checkbox"
  aria-checked={hecho}
  aria-label={etiqueta}
  style:--c={color}
  style:width="{tam}px"
  style:height="{tam}px"
  onclick={alCambiar}
>
  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.5 2.5L12 5.5" /></svg>
</button>

<style>
  .marca {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    padding: 0;
    border: 1.5px solid var(--borde-control);
    border-radius: 50%;
    background: none;
    transition:
      background var(--medio) var(--curva),
      transform var(--rapido) var(--curva);
  }
  /* Zona de clic de 44 px alrededor del círculo, sin cambiar el dibujo. */
  .marca::after {
    content: "";
    position: absolute;
    top: 50%;
    left: 50%;
    width: 44px;
    height: 44px;
    transform: translate(-50%, -50%);
  }
  .marca:hover:not(.hecho) {
    border-color: var(--c);
  }
  .marca:active {
    transform: scale(0.88);
  }
  .marca svg {
    width: 70%;
    height: 70%;
    fill: none;
    stroke: var(--sobre-acento);
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 12;
    stroke-dashoffset: 12;
    transition: stroke-dashoffset var(--medio) var(--curva);
  }
  .hecho {
    border-color: var(--c);
    background: var(--c);
  }
  .hecho svg {
    stroke-dashoffset: 0;
  }
</style>
