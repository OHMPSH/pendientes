<script lang="ts">
  import Portada from "./Portada.svelte";
  import Boton from "./Boton.svelte";
  import { dinero } from "../lib/texto";
  import type { Deseo } from "../lib/tipos";

  let { deseo, guardar, cerrar }: { deseo: Deseo; guardar: (d: Deseo) => void; cerrar: () => void } = $props();

  const TIPO = { comprar: "Comprar", viaje: "Viaje", aprender: "Aprender", meta: "Meta" };
  const PRIORIDAD = { 1: "Baja", 2: "Media", 3: "Alta" };
  // La nota se edita localmente y se guarda al salir del campo.
  let nota = $state("");
  $effect(() => {
    nota = deseo.nota;
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && cerrar()} />

<aside aria-label="Detalle de {deseo.nombre}">
  <div class="arriba">
    <Boton tipo="sutil" icono="cerrar" titulo="Cerrar" onclick={cerrar} />
  </div>
  <div class="portada"><Portada titulo={deseo.nombre} paleta={deseo.portada} icono={deseo.tipo === "comprar" ? "pago" : deseo.tipo} /></div>
  <h2>{deseo.nombre}</h2>
  <dl>
    <div><dt>Tipo</dt><dd>{TIPO[deseo.tipo]}</dd></div>
    <div><dt>Precio aproximado</dt><dd>{deseo.precio ? dinero(deseo.precio) : "Sin precio"}</dd></div>
    <div><dt>Prioridad</dt><dd>{PRIORIDAD[deseo.prioridad]}</dd></div>
  </dl>
  <label class="nota">
    <span>Nota</span>
    <textarea class="campo" rows="3" bind:value={nota} onblur={() => nota !== deseo.nota && guardar({ ...deseo, nota })} placeholder="Algo que quieras recordar"></textarea>
  </label>
  <div class="acciones">
    <Boton tipo="principal" icono="check" onclick={() => guardar({ ...deseo, cumplido: !deseo.cumplido })}>
      {deseo.cumplido ? "Regresar a la lista" : "Marcar como cumplido"}
    </Boton>
    {#if deseo.enlace}
      <a class="enlace" href={deseo.enlace} target="_blank" rel="noreferrer">Abrir enlace</a>
    {/if}
  </div>
</aside>

<style>
  aside {
    flex: none;
    width: 340px;
    height: 100%;
    padding: var(--esp-4) var(--esp-5) var(--esp-5);
    overflow-y: auto;
    border-left: 1px solid var(--borde);
    background: var(--vidrio-fuerte);
    animation: entrar var(--medio) var(--curva);
  }
  @keyframes entrar {
    from {
      opacity: 0;
      transform: translateX(12px);
    }
  }
  .arriba {
    display: flex;
    justify-content: flex-end;
  }
  .portada {
    width: 70%;
    margin: 0 auto var(--esp-4);
  }
  h2 {
    margin-bottom: var(--esp-4);
    font-family: var(--letra-display);
    font-size: var(--t-xl);
    font-weight: 700;
    text-align: center;
  }
  dl {
    margin: 0 0 var(--esp-4);
  }
  dl div {
    display: flex;
    justify-content: space-between;
    padding: var(--esp-2) 0;
    border-top: 1px solid var(--borde);
  }
  dt {
    color: var(--texto-2);
  }
  dd {
    margin: 0;
    font-weight: 600;
  }
  .nota {
    display: flex;
    flex-direction: column;
    gap: var(--esp-1);
    color: var(--texto-2);
    font-size: var(--t-s);
  }
  textarea {
    height: auto;
    padding: var(--esp-2) var(--esp-3);
    color: var(--texto);
    font-size: var(--t-m);
    resize: vertical;
  }
  .acciones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--esp-3);
    margin-top: var(--esp-4);
  }
  .enlace {
    color: var(--tinte);
    font-size: var(--t-s);
    font-weight: 600;
  }
</style>
