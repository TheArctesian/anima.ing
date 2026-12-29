<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import StoreUpdateGate from '$lib/store-updates/StoreUpdateGate.svelte';
  import { restartLines } from './restart/stops';
  import { useUpdates } from './updates.svelte';

  const updates = useUpdates();
  let problem = $state<string | null>(null);
  const shown = $derived(updates.snapshot.state);
  // What the restart stops, from the last look of the idle rule (UPD-013).
  const stops = $derived(updates.restartFacts === null ? [] : restartLines(updates.restartFacts.stops, updates.restartFacts.hubHere));

  async function restart(): Promise<void> {
    try {
      await updates.restart();
    } catch {
      problem = 'Could not restart. Quit and reopen Anima.ing.';
    }
  }
</script>

<Toast
  tone="update"
  title={shown.kind === 'ready' && !updates.closed ? `Anima ${shown.version} is ready` : null}
  action={{ label: 'Restart to update', run: restart }}
  dismiss={() => { updates.close(); }}
  {problem}
>
  <span>Restarts by itself when idle</span>
  {#if stops.length > 0}
    <ul>
      {#each stops as line (line)}<li>{line}</li>{/each}
    </ul>
  {/if}
</Toast>
<StoreUpdateGate />

<style>
  ul {
    margin: 0;
    padding-inline-start: var(--space-4);
  }
</style>
