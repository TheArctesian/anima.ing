<script lang="ts">
  import { tick } from 'svelte';
  import FindBar, { type FindState } from '../../details/FindBar.svelte';
  import Counts from '../Counts.svelte';
  import { scopeLabel, type Changes, type Scope } from '../git';
  import type { PanelState } from './ChangesPanel.svelte';

  interface Props {
    scope: Scope;
    turns: readonly number[];
    changes: Changes | undefined;
    phase: PanelState;
    wrap: boolean;
    finding: boolean;
    query: string;
    find: FindState;
    onScope: (scope: Scope) => void;
    onWrap: () => void;
    onRefresh: () => void;
    onFind: () => void;
    onCloseFind: () => void;
    onQuery: (value: string) => void;
    onStep: (direction: -1 | 1) => void;
  }

  const { scope, turns, changes, phase, wrap, finding, query, find, onScope, onWrap, onRefresh, onFind, onCloseFind, onQuery, onStep }: Props = $props();
  const searchId = $props.id();
  const key = (choice: Scope): string => (choice.scope === 'turn' ? `turn-${String(choice.turn)}` : choice.scope);
  const choices = $derived<readonly Scope[]>([{ scope: 'thread' }, { scope: 'uncommitted' }, ...turns.map((turn): Scope => ({ scope: 'turn', turn })).reverse()]);
  const refreshing = $derived(phase === 'loading');
  let trigger = $state<HTMLButtonElement>();
  let field = $state<HTMLInputElement>();

  async function toggleFind(): Promise<void> {
    if (finding) {
      onCloseFind();
      trigger?.focus();
    } else {
      onFind();
      await tick();
      field?.focus();
    }
  }
</script>

<header>
  <label>
    <span class="said">Show changes of</span>
    <select
      disabled={phase === 'loading' || phase === 'unsupported' || phase === 'no-repository'}
      value={key(scope)}
      onchange={(event) => {
        const chosen = choices.find((choice) => key(choice) === event.currentTarget.value);
        if (chosen !== undefined) onScope(chosen);
      }}
    >
      {#each choices as choice (key(choice))}
        <option value={key(choice)}>{scopeLabel(choice)}</option>
      {/each}
    </select>
  </label>
  {#if changes !== undefined}<Counts additions={changes.additions} deletions={changes.deletions} />{/if}
  <span class="tools">
    <button type="button" aria-expanded={finding} aria-controls={finding ? searchId : undefined} bind:this={trigger}
      onclick={() => { void toggleFind(); }}>Find in changes</button>
    <button type="button" aria-pressed={wrap} onclick={onWrap}>{wrap ? 'Disable line wrapping' : 'Enable line wrapping'}</button>
    <button type="button" disabled={phase === 'unsupported'} aria-disabled={refreshing || phase === 'unsupported'}
      onclick={() => { if (!refreshing) onRefresh(); }}>{refreshing ? 'Refreshing diff…' : 'Refresh diff'}</button>
  </span>
  {#if finding}
    <div class="find" id={searchId}>
      <FindBar {query} {find} words="Find in changes" bind:input={field}
        {onQuery} onNext={() => onStep(1)} onPrevious={() => onStep(-1)}
        onRetry={() => onQuery(query)} onClose={() => { void toggleFind(); }} />
    </div>
  {/if}
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    min-block-size: var(--git-panel-head);
    padding-block: var(--space-1);
    padding-inline: var(--space-4);
    border-block-end: var(--border-thin) solid var(--git-line);
  }

  select,
  .tools button {
    min-block-size: max(var(--git-file-row), calc(1em * var(--leading-normal) + 2 * var(--border-thin)));
    padding-block: 0;
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--git-line);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: inherit;
    font: inherit;
    font-size: var(--git-meta);
  }

  .find {
    flex: 1 1 100%;
    min-inline-size: 0;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-inline-start: auto;
  }

  .tools button[aria-pressed='true'],
  .tools button[aria-expanded='true'] {
    background: var(--surface-selected);
  }

  button[aria-disabled='true'] {
    opacity: var(--opacity-disabled);
  }

  select:focus-visible,
  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-focus) * -1);
  }

  .said {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
