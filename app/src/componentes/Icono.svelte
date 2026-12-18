<script lang="ts">
  import { ICONOS, type NombreIcono } from "../lib/iconos";
  let { nombre, tam = 20 }: { nombre: NombreIcono; tam?: number } = $props();
</script>

<svg
  width={tam}
  height={tam}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.7"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={ICONOS[nombre]} />
</svg>
