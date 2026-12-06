<script lang="ts">
  import type { Workflow } from '$lib/agent-threads/workspace/execution/workflows';
  import Control from '../../row/Control.svelte';

  interface Props {
    workflows: readonly Workflow[];
    evidence?: ReadonlySet<string> | undefined;
    busy: boolean;
    onReview: (workflow: string) => void;
    onOutput: (session: string) => void;
  }

  const { workflows, evidence, busy, onReview, onOutput }: Props = $props();
  const waiting = $derived(workflows.flatMap(({ id, name, steps }) => steps.flatMap((step) =>
    step.state.state === 'effects_unconfirmed' && !step.state.acknowledged
      ? [{ id, name, step: step.draft.name, session: step.state.attempt }]
      : [],
  )));
</script>

{#if waiting.length > 0}
  <section aria-label="Workflow steps that need you">
    <p class="details-label">Needs you</p>
    <ul>
      {#each waiting as item (item.session)}
        <li>
          <strong>{item.step}</strong>
          <span>{item.name} · Effects unconfirmed</span>
          <Control part="meta" blocked={busy} onclick={() => onReview(item.id)}>Review {item.step}</Control>
          {#if evidence?.has(item.session)}
            <Control part="meta" tone="muted" onclick={() => onOutput(item.session)}>Open terminal output</Control>
          {:else if evidence !== undefined}
            <span>Terminal output unavailable</span>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section { padding-inline: var(--details-row-pad); }
  p { margin: var(--space-2) 0; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: grid; gap: var(--space-1); margin-block-end: var(--space-2); overflow-wrap: anywhere; }
  span { color: var(--text-muted); }
</style>
