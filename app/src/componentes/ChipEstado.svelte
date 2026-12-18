<script lang="ts">
  import { colorEstado } from "../lib/estados";
  import type { Estado } from "../lib/tipos";
  let { estado }: { estado: Estado } = $props();
</script>

<span class="chip" style:--c={colorEstado(estado)}>{estado}</span>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 2px 10px 2px 8px;
    border-radius: var(--radio-chip);
    font-size: var(--t-xs);
    font-weight: 600;
    white-space: nowrap;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 14%, transparent);
  }
  .chip::before {
    content: "";
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--c);
  }
</style>
