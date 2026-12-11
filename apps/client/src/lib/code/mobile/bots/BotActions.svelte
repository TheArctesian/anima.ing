<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { playHaptic } from '$lib/desktop/haptics/haptics';
  import type { Bot } from '../../bots/api';
  import type { BotsState } from '../../bots/bots.svelte';

  const { bots, bot }: { bots: BotsState; bot: Bot } = $props();
  let busy = $state(false);
  let problem = $state<string | null>(null);

  async function toggle(): Promise<void> {
    if (busy) return;
    busy = true;
    const { id, state } = bot;
    problem = await bots.change(() => state === 'PAUSED' ? bots.api.resume(id) : bots.api.pause(id));
    busy = false;
    playHaptic(problem === null ? 'success' : 'error');
  }
</script>

<div class="actions">
  <FormButton size="lg" tone="secondary" disabled={busy} onclick={() => { bots.editing = bot.id; }}>Edit bot</FormButton>
  <FormButton size="lg" tone="secondary" disabled={busy} onclick={toggle}>{bot.state === 'PAUSED' ? 'Resume' : 'Pause'}</FormButton>
</div>
{#if problem}<p role="alert">{problem}</p>{/if}

<style>
  .actions { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-3); margin-block-start: var(--space-5); }
</style>
