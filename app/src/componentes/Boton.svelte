<script lang="ts">
  import type { Snippet } from "svelte";
  import Icono from "./Icono.svelte";
  import type { NombreIcono } from "../lib/iconos";

  let {
    tipo = "normal",
    icono,
    deshabilitado = false,
    titulo,
    onclick,
    children,
  }: {
    tipo?: "principal" | "normal" | "sutil" | "peligro";
    icono?: NombreIcono;
    deshabilitado?: boolean;
    titulo?: string;
    onclick?: (e: MouseEvent) => void;
    children?: Snippet;
  } = $props();
</script>

<button class={tipo} disabled={deshabilitado} title={titulo} aria-label={children ? undefined : titulo} {onclick}>
  {#if icono}<Icono nombre={icono} tam={18} />{/if}
  {#if children}<span>{@render children()}</span>{/if}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--esp-2);
    height: 34px;
    padding: 0 var(--esp-4);
    border: 1px solid var(--borde);
    border-radius: var(--radio-control);
    background: var(--superficie-2);
    font-size: var(--t-s);
    font-weight: 600;
    white-space: nowrap;
    transition:
      background var(--rapido) var(--curva),
      transform var(--rapido) var(--curva);
  }
  button:hover:not(:disabled) {
    background: color-mix(in srgb, var(--superficie-2) 80%, var(--texto) 8%);
  }
  button:active:not(:disabled) {
    transform: scale(0.97);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .principal {
    border-color: transparent;
    background: var(--acento);
    color: #fff;
  }
  .principal:hover:not(:disabled) {
    background: color-mix(in srgb, var(--acento) 88%, #fff);
  }
  .sutil {
    border-color: transparent;
    background: transparent;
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
    width: 34px;
    padding: 0;
  }
</style>
