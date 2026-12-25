<script lang="ts">
  import PostulacionesResumen from "./PostulacionesResumen.svelte";
  import PostulacionesLista from "./PostulacionesLista.svelte";
  import Ofertas from "./Ofertas.svelte";
  import PorRevisar from "./PorRevisar.svelte";

  let { vista, ir, alCambiar }: { vista: string; ir: (vista: string) => void; alCambiar: () => void } = $props();

  // Etapa del embudo con la que se abre Activas; se olvida al salir de esa vista.
  let etapa = $state("");
  $effect(() => {
    if (vista !== "activas") etapa = "";
  });
</script>

{#if vista === "resumen"}
  <PostulacionesResumen
    {ir}
    verEtapa={(e) => {
      etapa = e;
      ir("activas");
    }}
  />
{:else if vista === "ofertas"}
  <Ofertas {alCambiar} />
{:else if vista === "revisar"}
  <PorRevisar {alCambiar} />
{:else}
  {#key vista}<PostulacionesLista soloActivas={vista === "activas"} bind:etapa />{/key}
{/if}
