<script lang="ts">
  import type { SVGAttributes } from 'svelte/elements';
  let props: SVGAttributes<SVGSVGElement> = $props();
</script>

<svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
  <path d="M4 12.5C4 6.5 7 4 12 4s8 2.5 8 8.5V16c-2 2.5-5 4-8 4s-6-1.5-8-4Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
  <path d="M4.5 11h15M9.5 14v2.5M14.5 14v2.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" />
</svg>
