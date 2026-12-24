<script lang="ts">
  import type { Snippet } from "svelte";
  let {
    titulo,
    subtitulo,
    acciones,
  }: { titulo: string; subtitulo?: string; acciones?: Snippet } = $props();
</script>

<header>
  <div>
    <h1>{titulo}</h1>
    {#if subtitulo}<p>{subtitulo}</p>{/if}
  </div>
  {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
</header>

<style>
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--esp-4);
    margin-bottom: var(--esp-5);
  }
  h1 {
    font-family: var(--letra-display);
    font-size: var(--t-2xl);
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  p {
    margin-top: var(--esp-1);
    color: var(--texto-2);
  }
  .acciones {
    display: flex;
    gap: var(--esp-2);
  }
</style>
