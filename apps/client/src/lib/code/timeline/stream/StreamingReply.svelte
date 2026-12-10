<script lang="ts">
  import { streamText } from '$lib/motion/stream/text.svelte';
  import Prose from '../Prose.svelte';
  import type { VisualReply } from '../visual/selection';

  const { text, visual }: { text: string; visual?: VisualReply | undefined } = $props();
  const revealed = streamText(() => text);
</script>

<Prose text={revealed.value} streaming {visual} />
