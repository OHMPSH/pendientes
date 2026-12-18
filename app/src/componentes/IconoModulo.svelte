<script lang="ts">
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  /** Icono de línea en un cuadro carbón; en naranja cuando representa lo activo. */
  let { icono, tam = 36, activo = false }: { icono: NombreIcono; tam?: number; activo?: boolean } = $props();
</script>

<span class="cuadro" class:activo style:width="{tam}px" style:height="{tam}px">
  <Icono nombre={icono} tam={Math.round(tam * 0.5)} />
</span>

<style>
  .cuadro {
    display: grid;
    place-items: center;
    flex: none;
    border: 1px solid var(--borde-fuerte);
    border-radius: 30%;
    background: var(--tarjeta-2);
    color: var(--texto);
    transition:
      color var(--rapido) var(--curva),
      background var(--rapido) var(--curva),
      border-color var(--rapido) var(--curva);
  }
  .activo {
    border-color: var(--acento-borde);
    background: var(--acento-fondo);
    color: var(--acento);
  }
</style>
