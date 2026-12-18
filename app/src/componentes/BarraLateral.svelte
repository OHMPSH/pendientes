<script lang="ts">
  import Icono from "./Icono.svelte";
  import { SECCIONES, type Pantalla } from "../lib/navegacion";

  let {
    actual,
    porRevisar,
    tema,
    ir,
    cambiarTema,
  }: {
    actual: Pantalla;
    porRevisar: number;
    tema: "oscuro" | "claro";
    ir: (p: Pantalla) => void;
    cambiarTema: () => void;
  } = $props();
</script>

<nav aria-label="Secciones">
  <div class="marca">
    <img src="/icono.svg" alt="" width="28" height="28" />
    <span class="texto">Pendientes</span>
  </div>

  <ul>
    {#each SECCIONES as s (s.id)}
      <li>
        <button
          class:activo={actual === s.id}
          aria-current={actual === s.id ? "page" : undefined}
          title={s.nombre}
          onclick={() => ir(s.id)}
        >
          <Icono nombre={s.icono} />
          <span class="texto">{s.nombre}</span>
          {#if s.id === "revisar" && porRevisar > 0}
            <span class="contador" aria-label="{porRevisar} correos por revisar">{porRevisar}</span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>

  <div class="pie">
    <button
      title={tema === "oscuro" ? "Usar tema claro" : "Usar tema oscuro"}
      onclick={cambiarTema}
    >
      <Icono nombre={tema === "oscuro" ? "sol" : "luna"} />
      <span class="texto">{tema === "oscuro" ? "Tema claro" : "Tema oscuro"}</span>
    </button>
    <button class:activo={actual === "ajustes"} title="Ajustes" onclick={() => ir("ajustes")}>
      <Icono nombre="ajustes" />
      <span class="texto">Ajustes</span>
    </button>
  </div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    width: var(--barra-ancho);
    height: 100%;
    padding: var(--esp-4) var(--esp-3);
    background: var(--barra);
    backdrop-filter: blur(20px) saturate(1.4);
    border-right: 1px solid var(--borde);
    transition: width var(--medio) var(--curva);
  }
  .marca {
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    padding: var(--esp-1) var(--esp-2) var(--esp-5);
    font-family: var(--letra-display);
    font-size: var(--t-l);
    font-weight: 600;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--esp-3);
    width: 100%;
    height: 38px;
    padding: 0 var(--esp-3);
    border: 0;
    border-radius: var(--radio-control);
    background: transparent;
    color: var(--texto-2);
    font-size: var(--t-m);
    font-weight: 500;
    text-align: left;
    transition:
      background var(--rapido) var(--curva),
      color var(--rapido) var(--curva);
  }
  button:hover {
    color: var(--texto);
    background: color-mix(in srgb, var(--texto) 6%, transparent);
  }
  button.activo {
    color: var(--texto);
    background: var(--acento-fondo);
  }
  /* Indicador a la izquierda de la sección activa, como en Discord. */
  button.activo::before {
    content: "";
    position: absolute;
    left: calc(-1 * var(--esp-3));
    top: 9px;
    bottom: 9px;
    width: 4px;
    border-radius: 0 4px 4px 0;
    background: var(--acento);
  }
  .contador {
    margin-left: auto;
    min-width: 20px;
    padding: 0 6px;
    border-radius: var(--radio-chip);
    background: var(--peligro);
    color: #fff;
    font-size: var(--t-xs);
    font-weight: 700;
    line-height: 20px;
    text-align: center;
  }
  .pie {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: auto;
  }

  /* Ventana angosta: solo iconos. */
  @media (max-width: 1100px) {
    nav {
      width: var(--barra-ancho-mini);
      align-items: center;
    }
    .texto {
      display: none;
    }
    .marca {
      padding-inline: 0;
    }
    button {
      justify-content: center;
      width: 44px;
      padding: 0;
    }
    .contador {
      position: absolute;
      top: 2px;
      right: 0;
      min-width: 18px;
      line-height: 18px;
      font-size: 11px;
    }
  }
</style>
