<script lang="ts">
  import type { SVGAttributes } from 'svelte/elements';
  import IconParts from '$lib/icons/IconParts.svelte';
  import { iconShape } from '$lib/icons/icons';

  /** The props of a Lucide icon. A filled mark has no stroke: the `strokeWidth` that CodeIcon gives changes nothing. */
  type Props = SVGAttributes<SVGSVGElement> & { strokeWidth?: number | string };

  const props: Props = $props();
  const shape = iconShape('simple-icons:openai');
</script>

<!-- The mark of the maker of Codex. Its own colours are only black, so it is drawn in the text colour (UI-014). It names
     the program only, beside a choice or a thread of it, as T3 Code's `ProviderInstanceIcon.tsx` does. -->
<svg {...props} viewBox="0 0 {shape.width} {shape.height}" fill="currentColor"><IconParts parts={shape.parts} /></svg>
