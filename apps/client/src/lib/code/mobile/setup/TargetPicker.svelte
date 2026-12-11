<script lang="ts">
  import { SvelteMap } from 'svelte/reactivity';
  import { programName } from '$lib/agent-threads/thread';
  import { playHaptic } from '$lib/desktop/haptics/haptics';
  import type { StartTarget } from '../api';

  const { targets, machines, selected, choose, disabled }: {
    targets: readonly StartTarget[];
    machines: ReadonlyMap<string, string>;
    selected: StartTarget | null;
    choose: (target: StartTarget) => void;
    disabled: boolean;
  } = $props();
  let query = $state('');
  const groups = $derived.by(() => {
    const result = new SvelteMap<string, StartTarget[]>();
    const terms = query.toLocaleLowerCase().trim().split(/\s+/);
    for (const target of targets) {
      const name = machines.get(target.device) ?? target.device;
      const label = [name, target.folder, programName(target.program)].join(' ').toLocaleLowerCase();
      if (!terms.every((term) => label.includes(term))) continue;
      const rows = result.get(target.device) ?? [];
      rows.push(target);
      result.set(target.device, rows);
    }
    return result;
  });
</script>

<label>Find a project
  <input type="search" bind:value={query} placeholder="Computer, folder or agent" />
</label>
<div class="targets">
  {#each groups as [device, rows] (device)}
    <fieldset>
      <legend>{machines.get(device) ?? device}</legend>
      {#each rows as target (target)}
        <button type="button" {disabled} aria-pressed={selected === target} onclick={() => {
          choose(target);
          playHaptic('selection');
        }}>
          <span>{target.folder}</span>
          <strong>{programName(target.program)}{selected === target ? ' ✓' : ''}</strong>
        </button>
      {/each}
    </fieldset>
  {:else}
    <p role="status">No matches. Try another computer, folder or agent.</p>
  {/each}
</div>

<style>
  input, button {
    box-sizing: border-box;
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--target-min-touch);
    padding: var(--space-2);
    background: var(--surface-sunken);
    border: var(--border-thin) solid var(--border-subtle);
    color: var(--text);
    font: inherit;
    font-size: var(--text-lg);
    border-radius: var(--radius-md);
  }
  .targets { max-block-size: 35dvh; overflow-y: auto; }
  fieldset { min-inline-size: 0; }
  legend { max-inline-size: 100%; }
  fieldset button {
    display: grid;
    text-align: start;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
    border-radius: var(--radius-md);
  }
  button + button { margin-block-start: var(--space-2); }
  button[aria-pressed="true"] { border-color: var(--text); background: var(--surface-base); }
</style>
