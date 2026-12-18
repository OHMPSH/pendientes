<script lang="ts">
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  /** Portada de un deseo: tarjeta carbón con su icono grande en línea fina y el título abajo. */
  let { titulo, icono }: { titulo: string; icono: NombreIcono } = $props();
</script>

<div class="portada">
  <span class="figura"><Icono nombre={icono} tam={64} /></span>
  <span class="titulo">{titulo}</span>
</div>

<style>
  .portada {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    aspect-ratio: 1;
    padding: var(--esp-4);
    border: 1px solid var(--borde);
    border-radius: var(--radio-panel);
    overflow: hidden;
    background:
      radial-gradient(rgba(255, 255, 255, 0.05) 1px, transparent 1.4px) 0 0 / 14px 14px,
      linear-gradient(180deg, #19191c, #121214);
    transition: border-color var(--rapido) var(--curva);
  }
  .figura {
    position: absolute;
    top: 42%;
    left: 50%;
    color: #4a4a52;
    transform: translate(-50%, -50%);
  }
  .figura :global(svg) {
    stroke-width: 1.1;
  }
  .titulo {
    position: relative;
    font-size: var(--t-l);
    font-weight: 600;
    line-height: 1.2;
    letter-spacing: -0.01em;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
</style>
