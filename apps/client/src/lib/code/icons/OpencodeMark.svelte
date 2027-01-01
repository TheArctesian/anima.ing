<script lang="ts">
  import type { SVGAttributes } from 'svelte/elements';
  let props: SVGAttributes<SVGSVGElement> = $props();
</script>

<svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" {...props}>
  <path d="M6 4h12v16H6Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" />
  <path d="M10 11h4v5h-4Z" fill="currentColor" />
</svg>
