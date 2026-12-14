<script lang="ts">
  import type { BotEventKind } from '$lib/hub/generated/graphql';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { EVENT_CHIPS, eventWords } from '../words';
  import type { BotDraft } from './form';
  import ScheduleFields from './ScheduleFields.svelte';

  interface Props {
    draft: BotDraft;
    phone?: boolean;
    error?: string | undefined;
  }

  let { draft = $bindable(), phone = false, error }: Props = $props();
  const EVENTS: readonly BotEventKind[] = ['MENTION', 'LABEL', 'FAILED_WORKFLOW_RUN', 'ISSUE_OPENED', 'PULL_REQUEST_OPENED'];
  const handle = $derived(`@anima-${draft.name === '' ? 'name' : draft.name}`);
  const scheduled = $derived(draft.mode !== 'none');

  function toggle(kind: BotEventKind): void {
    draft.events = draft.events.includes(kind) ? draft.events.filter((each) => each !== kind) : [...draft.events, kind];
  }
</script>

<!-- "Runs when" (THR-266, THR-267, THR-293, THR-294): the events of GitHub and the schedule as toggles; the schedule opens its fields under them. -->
<div class="when" role="group" aria-label="Runs when">
  <p class="label">Runs when</p>
  <div class="toggles">
    {#each EVENTS as kind (kind)}
      <button type="button" class="toggle" aria-pressed={draft.events.includes(kind)} title={eventWords(kind, handle)} onclick={() => toggle(kind)}>
        {#if draft.events.includes(kind)}<CodeIcon name="check" />{/if}{EVENT_CHIPS[kind]}
      </button>
    {/each}
    <button type="button" class="toggle" aria-pressed={scheduled} aria-expanded={scheduled} onclick={() => (draft.mode = scheduled ? 'none' : 'time')}>
      {#if scheduled}<CodeIcon name="check" />{:else}<CodeIcon name="calendar-clock" />{/if}On a schedule…
    </button>
  </div>
  {#if scheduled}<ScheduleFields {phone} bind:draft error={error} />{:else if error !== undefined}<p class="error" role="alert">{error}</p>{/if}
  <p class="quiet">A mention, a label or an opened issue or pull request starts a run only for an account of "Who may ask"; a pull request from a fork starts none.</p>
</div>

<style>
  .when {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .label {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .toggle {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-body);
    cursor: pointer;
  }

  .toggle:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .toggle[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--accent-tint);
    color: var(--text);
  }

  .toggle :global(.code-icon) {
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
  }

  .toggle[aria-pressed='true'] :global(.code-icon) {
    color: var(--accent);
  }

  .toggle:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .quiet,
  .error {
    margin: 0;
    font-size: var(--code-text-meta);
  }

  .quiet {
    color: var(--code-quiet-text);
  }

  .error {
    color: var(--status-down-text);
  }
</style>
