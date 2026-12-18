<script lang="ts">
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  /** Portada generada (sin imágenes externas): degradado de malla y el título encima. */
  let { titulo, paleta, icono }: { titulo: string; paleta: number; icono: NombreIcono } = $props();

  const PALETAS: [string, string, string][] = [
    ["#1b2a6b", "#3d7bff", "#9fd0ff"],
    ["#5a1630", "#ff5a5f", "#ffb36b"],
    ["#0f3b3a", "#18b58a", "#c7f5a8"],
    ["#1d1d2b", "#6b5cff", "#ff7ad9"],
    ["#3a2b05", "#e0a21b", "#fff1b8"],
    ["#2a0f3d", "#c43dff", "#ff9be0"],
    ["#0d2235", "#1594c9", "#6ff0e8"],
    ["#3b1d0b", "#ff7a3d", "#ffd3a1"],
    ["#10202a", "#4a6b80", "#d7e5ef"],
    ["#22112b", "#8a3dff", "#5fb6ff"],
    ["#1a2a12", "#5ea13a", "#e6f5b0"],
  ];
  const [a, b, c] = $derived(PALETAS[paleta % PALETAS.length]);
</script>

<div class="portada" style:--a={a} style:--b={b} style:--c={c}>
  <span class="titulo">{titulo}</span>
  <span class="icono"><Icono nombre={icono} tam={18} /></span>
</div>

<style>
  .portada {
    position: relative;
    aspect-ratio: 1;
    border-radius: var(--radio-panel);
    overflow: hidden;
    background:
      radial-gradient(70% 60% at 80% 85%, var(--c), transparent 70%),
      radial-gradient(90% 80% at 10% 100%, var(--b), transparent 70%),
      linear-gradient(155deg, var(--a) 10%, color-mix(in srgb, var(--a) 50%, var(--b)) 60%, var(--b));
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.18) inset,
      0 14px 30px -14px rgba(0, 0, 0, 0.7);
  }
  /* Disco de luz diagonal, como las portadas de playlists. */
  .portada::after {
    content: "";
    position: absolute;
    left: 38%;
    top: 46%;
    width: 46%;
    height: 22%;
    border-radius: 50%;
    background: color-mix(in srgb, var(--c) 70%, #fff);
    opacity: 0.55;
    transform: rotate(-28deg);
    filter: blur(1px);
  }
  .titulo {
    position: absolute;
    inset: 12px 14px auto;
    color: #fff;
    font-family: var(--letra-display);
    font-size: clamp(16px, 1.6vw, 22px);
    font-weight: 700;
    line-height: 1.1;
    letter-spacing: -0.01em;
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.35);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .icono {
    position: absolute;
    right: 10px;
    bottom: 10px;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.35);
    color: #fff;
    z-index: 1;
  }
</style>
