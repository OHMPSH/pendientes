<script lang="ts">
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  /** Cuadro redondeado con degradado e icono blanco, como las apps de iCloud. */
  let { icono, color, tam = 40 }: { icono: NombreIcono; color: [string, string]; tam?: number } = $props();
</script>

<span
  class="tile"
  style:--a={color[0]}
  style:--b={color[1]}
  style:width="{tam}px"
  style:height="{tam}px"
  style:border-radius="{Math.round(tam * 0.3)}px"
>
  <Icono nombre={icono} tam={Math.round(tam * 0.52)} />
</span>

<style>
  .tile {
    display: grid;
    place-items: center;
    flex: none;
    color: #fff;
    background:
      radial-gradient(120% 90% at 20% 0%, rgba(255, 255, 255, 0.35), transparent 55%),
      linear-gradient(150deg, var(--a), var(--b));
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.35) inset,
      0 6px 14px -6px color-mix(in srgb, var(--b) 70%, transparent);
  }
  .tile :global(svg) {
    stroke-width: 2;
    filter: drop-shadow(0 1px 1px rgba(0, 0, 0, 0.25));
  }
</style>
