<script lang="ts">
  import { streamText } from '$lib/motion/stream/text.svelte';
  import Prose from '../Prose.svelte';

  const { text }: { text: string } = $props();
  const revealed = streamText(() => text);
</script>

<Prose text={revealed.value} streaming />
