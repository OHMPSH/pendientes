<script lang="ts">
  import PostulacionesResumen from "./PostulacionesResumen.svelte";
  import PostulacionesLista from "./PostulacionesLista.svelte";
  import PorRevisar from "./PorRevisar.svelte";

  let { vista, ir, alCambiar }: { vista: string; ir: (vista: string) => void; alCambiar: () => void } = $props();
</script>

{#if vista === "resumen"}
  <PostulacionesResumen {ir} />
{:else if vista === "revisar"}
  <PorRevisar {alCambiar} />
{:else}
  {#key vista}<PostulacionesLista soloActivas={vista === "activas"} />{/key}
{/if}
