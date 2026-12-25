<script lang="ts">
  import type { Window } from "@tauri-apps/api/window";
  import { enTauri } from "../lib/api";

  /** Franja superior: sustituye la barra de título de Windows. Se arrastra y lleva los
      botones de la ventana. Fuera de Tauri solo se dibuja, para revisar el diseño. */
  let { prueba = false, sola = false }: { prueba?: boolean; sola?: boolean } = $props();
  let ventana: Window | null = null;
  let maximizada = $state(false);

  $effect(() => {
    if (!enTauri) return;
    let soltar = () => {};
    let montada = true;
    (async () => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const w = getCurrentWindow();
      ventana = w;
      const leer = async () => (maximizada = await w.isMaximized());
      await leer();
      const quitar = await w.onResized(leer);
      if (montada) soltar = quitar;
      else quitar();
    })();
    return () => {
      montada = false;
      soltar();
    };
  });
</script>

<!-- Como en Windows, los botones no entran en el orden del tabulador: con teclado se usa Alt+F4 o Win+flechas. -->
<div class="franja" data-tauri-drag-region>
  {#if prueba}<span class="prueba" data-tauri-drag-region>App de prueba: usa una copia de tus datos</span>{/if}
  {#if sola}<span class="prueba" data-tauri-drag-region>Sin conexión con la Raspberry: trabajando desde la laptop</span>{/if}
  <button tabindex="-1" aria-label="Minimizar" title="Minimizar" onclick={() => ventana?.minimize()}>
    <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5.5h10" /></svg>
  </button>
  <button
    tabindex="-1"
    aria-label={maximizada ? "Restaurar" : "Maximizar"}
    title={maximizada ? "Restaurar" : "Maximizar"}
    onclick={() => ventana?.toggleMaximize()}
  >
    <svg viewBox="0 0 10 10" aria-hidden="true">
      {#if maximizada}
        <path d="M2.5 2.5V1.7A1.2 1.2 0 0 1 3.7.5h4.6a1.2 1.2 0 0 1 1.2 1.2v4.6a1.2 1.2 0 0 1-1.2 1.2h-.8" />
        <rect x=".5" y="2.5" width="7" height="7" rx="1.2" />
      {:else}
        <rect x=".5" y=".5" width="9" height="9" rx="1.2" />
      {/if}
    </svg>
  </button>
  <button class="cerrar" tabindex="-1" aria-label="Cerrar" title="Cerrar" onclick={() => ventana?.close()}>
    <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.5.5l9 9M9.5.5l-9 9" /></svg>
  </button>
</div>

<style>
  .prueba {
    align-self: center;
    margin-right: auto;
    padding-left: var(--esp-6);
    color: var(--acento);
    font-size: var(--t-s);
  }
  .franja {
    display: flex;
    flex: none;
    justify-content: flex-end;
    height: var(--franja-alto);
    user-select: none;
  }
  button {
    display: grid;
    place-items: center;
    width: 46px;
    height: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--texto-2);
    cursor: default;
    transition: background var(--rapido) var(--curva);
  }
  button:hover {
    background: var(--superficie-2);
    color: var(--texto);
  }
  button:active {
    opacity: 0.7;
  }
  .cerrar:hover {
    background: var(--peligro);
    color: #000;
  }
  svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1;
  }
</style>
