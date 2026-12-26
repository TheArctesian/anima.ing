<script lang="ts">
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { localSnoozes } from '../../inbox/changes';
  import CustomSnoozeDialog from '../../inbox/CustomSnoozeDialog.svelte';
  import { snoozePresets } from '../../inbox/engine';

  const { open, onPick, onClose }: { open: boolean; onPick: (until: Date) => void; onClose: () => void } = $props();
  let custom = $state(false);
  const choices = $derived(open ? localSnoozes().filter((entry) => entry.kind === 'choice') : []);

  function choose(id: string): void {
    if (id === 'snooze-custom') {
      custom = true;
      return;
    }
    const preset = snoozePresets(new Date()).find((each) => each.id === id);
    if (preset === undefined) onClose();
    else onPick(preset.until);
  }

  function close(): void {
    custom = false;
    onClose();
  }
</script>

<!-- The snooze times of the desktop menu, as a sheet on a phone. -->
<Modal open={open && !custom} title="Snooze" onClose={close} dismissible solid>
  <ul class="code-project">
    {#each choices as choice (choice.id)}
      <li><button type="button" onclick={() => { choose(choice.id); }}>{choice.label}<span>{choice.detail ?? ''}</span></button></li>
    {/each}
  </ul>
</Modal>
<CustomSnoozeDialog phone open={open && custom} onClose={close} onPick={(until) => { custom = false; onPick(until); }} />

<style>
  ul {
    container: snooze / inline-size;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  :global(.surface):has(ul) > :global([data-dismiss]) {
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    overflow-wrap: anywhere;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding: var(--space-1) var(--space-2);
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-lg);
    text-align: start;
    cursor: pointer;
  }

  button:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }

  span {
    color: var(--text-secondary);
    font-size: var(--text-md);
    font-variant-numeric: tabular-nums;
  }

  @container snooze (inline-size < 16rem) {
    button {
      flex-direction: column;
      align-items: start;
      justify-content: center;
      gap: 0;
      padding-inline: 0;
    }
  }
</style>
