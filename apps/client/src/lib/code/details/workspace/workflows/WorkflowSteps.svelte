<script lang="ts">
  import type { Workflow, WorkflowStep } from '$lib/agent-threads/workspace/execution/workflows';
  import Control from '../../row/Control.svelte';

  interface Props {
    flow: Workflow;
    closedSessions: readonly string[];
    evidence?: ReadonlySet<string> | undefined;
    busy: boolean;
    runBlocked: boolean;
    onPrepare: (step: WorkflowStep) => void;
    onCancel: (step: WorkflowStep) => void;
    onConfirmContinue: (step: WorkflowStep) => void;
    onOutput: (session: string) => void;
  }

  const { flow, closedSessions, evidence, busy, runBlocked, onPrepare, onCancel, onConfirmContinue, onOutput }: Props = $props();
  const next = $derived(flow.steps.find(({ state }) => !(state.state === 'reported' && state.result === 'passed')
    && !(state.state === 'effects_unconfirmed' && state.acknowledged)));
</script>

<ol class="steps" aria-label="Workflow steps">
  {#each flow.steps as step (step.id)}
    {@const state = step.state}
    {@const closed = state.state === 'effects_unconfirmed' && closedSessions.includes(state.attempt)}
    <li>
      <strong>{step.draft.name}</strong>
      <p>
        {#if state.state === 'reserved'}Waiting for terminal result
        {:else if state.state === 'reported'}
          {state.result === 'passed' ? 'Passed' : 'Failed'}{state.exit_code === undefined ? '' : ` (exit ${String(state.exit_code)})`}
        {:else if state.state === 'effects_unconfirmed'}
          {closed ? 'Script terminal closed. ' : ''}
          {state.acknowledged ? 'Effects unconfirmed · Acknowledged' : 'Effects unconfirmed'}
        {:else}Pending{/if}
      </p>
      {#if state.state !== 'pending'}
        <code class="receipt" title={state.attempt}>Session {state.attempt}</code>
        {#if !closed && evidence?.has(state.attempt) && (state.state !== 'effects_unconfirmed' || state.acknowledged)}
          <Control part="meta" tone="muted" onclick={() => onOutput(state.attempt)}>Open terminal output</Control>
        {/if}
      {/if}
      {#if next?.id === step.id}
        {#if state.state === 'pending'}
          {#if flow.control?.paused !== true}
            <Control part="meta" tone="primary" blocked={busy || runBlocked} onclick={() => onPrepare(step)}>Review and run</Control>
          {/if}
        {:else if state.state === 'reserved'}
          <Control part="meta" blocked={busy} onclick={() => onCancel(step)}>Cancel running step</Control>
        {:else if state.state === 'effects_unconfirmed' && !state.acknowledged}
          <Control part="meta" blocked={busy} onclick={() => onConfirmContinue(step)}>Continue workflow</Control>
        {/if}
      {/if}
    </li>
  {/each}
</ol>

<style>
  .steps {
    margin: var(--space-2) 0 var(--space-2) var(--space-6);
    padding-inline-start: var(--space-2);
    color: var(--text);
    font-size: var(--code-text-small);
  }

  li {
    padding-block: var(--space-2);
    padding-inline-start: var(--space-1);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  li:last-child {
    border-block-end: 0;
  }

  strong,
  p {
    overflow-wrap: anywhere;
  }

  p {
    margin: var(--space-1) 0;
    color: var(--text-muted);
  }

  .receipt {
    display: block;
    margin-block-end: var(--space-1);
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }
</style>
