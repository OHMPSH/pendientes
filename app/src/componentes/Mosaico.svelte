<script lang="ts">
  import type { Snippet } from "svelte";
  import IconoModulo from "./IconoModulo.svelte";
  import type { DefModulo } from "../lib/navegacion";

  /** Panel de Hoy: vidrio con un brillo del color de su módulo en la esquina. */
  let {
    def,
    titulo,
    abrir,
    clase = "",
    children,
  }: { def: DefModulo; titulo: string; abrir?: () => void; clase?: string; children: Snippet } = $props();
</script>

<section class="vidrio mosaico {clase}" style:--a={def.color[0]} aria-label={titulo}>
  <header>
    <IconoModulo icono={def.icono} color={def.color} tam={30} />
    <h2>{titulo}</h2>
    {#if abrir}<button class="abrir" onclick={abrir}>Abrir {def.nombre.toLowerCase()}</button>{/if}
  </header>
  <div class="cuerpo">{@render children()}</div>
</section>

<style>
  .mosaico {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: var(--esp-4) var(--esp-5) var(--esp-5);
    overflow: hidden;
  }
  .mosaico::before {
    content: "";
    position: absolute;
    inset: -40% auto auto -20%;
    width: 70%;
    height: 90%;
    background: radial-gradient(closest-side, color-mix(in srgb, var(--a) 22%, transparent), transparent);
    pointer-events: none;
  }
  header {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    margin-bottom: var(--esp-3);
  }
  h2 {
    flex: 1;
    font-size: var(--t-l);
    font-weight: 650;
  }
  .abrir {
    padding: 4px 10px;
    border: 0;
    border-radius: var(--radio-chip);
    background: transparent;
    color: var(--texto-3);
    font-size: var(--t-s);
    transition:
      color var(--rapido) var(--curva),
      background var(--rapido) var(--curva);
  }
  .abrir:hover {
    background: var(--superficie-2);
    color: var(--texto);
  }
  .cuerpo {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }
</style>
