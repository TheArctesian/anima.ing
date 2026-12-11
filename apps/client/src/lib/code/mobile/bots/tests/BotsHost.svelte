<script lang="ts">
  import type { BotsState } from '../../../bots/bots.svelte';
  import { provideBots } from '../../../bots/context';
  import MobileBots from '../MobileBots.svelte';

  const { bots }: { bots: BotsState } = $props();
  // The route gives the bots once, as the Code page does.
  // svelte-ignore state_referenced_locally
  provideBots(bots);
</script>

<MobileBots />
