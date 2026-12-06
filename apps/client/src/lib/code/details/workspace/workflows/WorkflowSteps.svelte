<script lang="ts">
  import type { Workflow, WorkflowStep } from '$lib/agent-threads/workspace/workflows';
  import Control from '../../row/Control.svelte';

  interface Props {
    flow: Workflow;
    busy: boolean;
    onPrepare: (step: WorkflowStep) => void;
    onConfirmContinue: (step: WorkflowStep) => void;
    onOutput: (session: string) => void;
  }

  const { flow, busy, onPrepare, onConfirmContinue, onOutput }: Props = $props();
  const next = $derived(flow.steps.find(({ state }) => !(state.state === 'reported' && state.result === 'passed')
    && !(state.state === 'effects_unconfirmed' && state.acknowledged)));
</script>

<ol class="steps" aria-label="Workflow steps">
  {#each flow.steps as step (step.id)}
    {@const state = step.state}
    <li>
      <strong>{step.draft.name}</strong>
      <p>
        {#if state.state === 'reserved'}Waiting for terminal result
        {:else if state.state === 'reported'}
          {state.result === 'passed' ? 'Passed' : 'Failed'}{state.exit_code === undefined ? '' : ` (exit ${String(state.exit_code)})`}
        {:else if state.state === 'effects_unconfirmed'}
          {state.acknowledged ? 'Effects unconfirmed · Acknowledged' : 'Effects unconfirmed'}
        {:else}Pending{/if}
      </p>
      {#if state.state !== 'pending'}
        <code class="receipt" title={state.attempt}>Session {state.attempt}</code>
        <Control part="meta" tone="muted" onclick={() => onOutput(state.attempt)}>Open terminal output</Control>
      {/if}
      {#if next?.id === step.id}
        {#if state.state === 'pending'}
          <Control part="meta" tone="primary" blocked={busy} onclick={() => onPrepare(step)}>Review and run</Control>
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
    font-size: var(--code-text-xs, inherit);
    overflow-wrap: anywhere;
  }
</style>
