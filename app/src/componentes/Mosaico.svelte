<script lang="ts">
  import type { Snippet } from "svelte";
  import IconoModulo from "./IconoModulo.svelte";
  import Icono from "./Icono.svelte";
  import type { DefModulo } from "../lib/navegacion";

  /** Tarjeta de Hoy con la esquina superior derecha recortada, donde vive el botón para abrir el módulo. */
  let {
    def,
    titulo,
    abrir,
    clase = "",
    children,
  }: { def: DefModulo; titulo: string; abrir?: () => void; clase?: string; children: Snippet } = $props();
</script>

<section class="tarjeta mosaico {clase}" aria-label={titulo}>
  <header>
    <IconoModulo icono={def.icono} tam={32} />
    <div>
      <span class="modulo">{def.nombre}</span>
      <h2>{titulo}</h2>
    </div>
  </header>
  {#if abrir}
    <div class="recorte">
      <button class="abrir" onclick={abrir} aria-label="Abrir {def.nombre.toLowerCase()}" title="Abrir {def.nombre.toLowerCase()}">
        <Icono nombre="abrir" tam={18} />
      </button>
    </div>
  {/if}
  <div class="cuerpo">{@render children()}</div>
</section>

<style>
  .mosaico {
    --r: 20px;
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: var(--esp-4) var(--esp-5) var(--esp-5);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    min-height: 44px;
    margin-bottom: var(--esp-4);
    padding-right: 64px;
  }
  header div {
    display: flex;
    flex-direction: column;
  }
  .modulo {
    color: var(--texto-3);
    font-size: var(--t-xs);
  }
  h2 {
    font-size: var(--t-l);
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  /* El recorte: un bloque del color del fondo que muerde la esquina; sus bordes
     izquierdo e inferior continúan el borde de la tarjeta, con curvas cóncavas
     (las dos ::before/::after) donde se une a los lados. */
  .recorte {
    position: absolute;
    top: -1px;
    right: -1px;
    padding: 0 0 8px 8px;
    border-bottom-left-radius: var(--r);
    border-left: 1px solid var(--borde);
    border-bottom: 1px solid var(--borde);
    background: var(--fondo);
  }
  .recorte::before,
  .recorte::after {
    content: "";
    position: absolute;
    width: var(--r);
    height: var(--r);
    background: radial-gradient(
      circle at 0 100%,
      transparent calc(var(--r) - 1px),
      var(--borde) calc(var(--r) - 1px),
      var(--borde) var(--r),
      var(--fondo) calc(var(--r) + 0.5px)
    );
    pointer-events: none;
  }
  .recorte::before {
    top: 0;
    left: calc(-1 * var(--r) - 1px);
  }
  .recorte::after {
    right: 0;
    bottom: calc(-1 * var(--r) - 1px);
  }
  .abrir {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border: 1px solid var(--borde-fuerte);
    border-radius: 50%;
    background: var(--tarjeta);
    color: var(--texto-2);
    transition:
      color var(--rapido) var(--curva),
      border-color var(--rapido) var(--curva),
      background var(--rapido) var(--curva);
  }
  .abrir:hover {
    border-color: var(--acento-borde);
    background: var(--acento-fondo);
    color: var(--acento);
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }
</style>
