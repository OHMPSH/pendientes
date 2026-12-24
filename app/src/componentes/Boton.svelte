<script lang="ts">
  import type { Snippet } from "svelte";
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  let {
    tipo = "normal",
    icono,
    deshabilitado = false,
    enviar = false,
    titulo,
    onclick,
    children,
  }: {
    tipo?: "principal" | "normal" | "sutil" | "peligro";
    icono?: NombreIcono;
    deshabilitado?: boolean;
    /** Envía el formulario donde está. */
    enviar?: boolean;
    titulo?: string;
    onclick?: (e: MouseEvent) => void;
    children?: Snippet;
  } = $props();
</script>

<button type={enviar ? "submit" : "button"} class={tipo} disabled={deshabilitado} title={titulo} aria-label={children ? undefined : titulo} {onclick}>
  {#if icono}<Icono nombre={icono} tam={18} />{/if}
  {#if children}<span>{@render children()}</span>{/if}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--esp-2);
    height: 36px;
    padding: 0 var(--esp-4);
    border: 1px solid var(--borde-fuerte);
    border-radius: var(--radio-control);
    background: var(--superficie-2);
    font-size: var(--t-s);
    font-weight: 600;
    white-space: nowrap;
    box-shadow: 0 1px 0 rgba(255, 255, 255, 0.06) inset;
    transition:
      background var(--rapido) var(--curva),
      transform var(--rapido) var(--curva);
  }
  button:hover:not(:disabled) {
    background: var(--superficie-3);
  }
  button:active:not(:disabled) {
    transform: scale(0.97);
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  /* Botón principal: cobre sólido, el único color fuerte de la pantalla. */
  .principal {
    border-color: transparent;
    background: var(--acento);
    color: var(--sobre-acento);
    box-shadow:
      0 1px 0 rgba(255, 255, 255, 0.4) inset,
      0 8px 20px -12px rgba(224, 142, 121, 0.45);
  }
  .principal:hover:not(:disabled) {
    background: var(--acento-claro);
  }
  .sutil {
    border-color: transparent;
    background: transparent;
    box-shadow: none;
    color: var(--texto-2);
  }
  .sutil:hover:not(:disabled) {
    color: var(--texto);
    background: var(--superficie-2);
  }
  .peligro {
    color: var(--peligro);
  }
  button:not(:has(span)) {
    width: 36px;
    padding: 0;
  }
</style>
