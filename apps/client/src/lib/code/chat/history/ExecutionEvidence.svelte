<script lang="ts">
  import type { RunRow } from '$lib/agent-threads/live/run';
  import { programName } from '$lib/agent-threads/thread';
  import { visibleApprovalText } from '../../approval/approval';
  import { subject } from '../../timeline/words';
  import type { Turn, WorkEntry } from '../../timeline/turns';

  const { turn, thread }: { turn: Turn; thread: RunRow } = $props();
  const steps = $derived(turn.parts.flatMap((part) =>
    part.kind === 'work' ? part.entries.filter((entry) => entry.kind === 'command' && entry.receipt !== undefined) : [],
  ));

  function result(step: WorkEntry): string {
    if (step.receipt === 'missing') return 'Effects unconfirmed';
    return step.tool?.failed === true ? 'Provider reported failure' : 'Provider reported success';
  }
</script>

{#if steps.length > 0}
  <details aria-label="Execution evidence">
    <summary>Execution evidence</summary>
    <p>{programName(thread.program)} · Current thread folder <bdi>{visibleApprovalText(thread.folder)}</bdi></p>
    <ol>
      {#each steps as step (step.key)}
        <li>
          <details>
            <summary><code>{visibleApprovalText(subject(step) || 'Command')}</code> <span>{result(step)}</span></summary>
            {#if step.tool?.output}
              <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
              <pre role="group" aria-label="Command output" tabindex="0" data-own-keys>{visibleApprovalText(step.tool.output)}</pre>
            {:else}
              <p>No command output was retained.</p>
            {/if}
          </details>
        </li>
      {/each}
    </ol>
  </details>
{/if}

<style>
  details {
    min-inline-size: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  summary {
    padding: var(--space-1);
    border-radius: var(--radius-md);
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  p {
    overflow-wrap: anywhere;
  }

  code {
    margin-inline-end: var(--space-2);
    color: var(--text);
  }

  pre {
    max-block-size: 16rem;
    padding: var(--space-2);
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
