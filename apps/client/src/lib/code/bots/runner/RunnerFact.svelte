<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram, HubRunner } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { programWords, runnerWords, sizeWords } from './runner';

  interface Props {
    bots: BotsState;
    program: AgentThreadLaunchProgram;
  }

  const { bots, program }: Props = $props();
  let runner = $state.raw<HubRunner | null>(null);
  let problem = $state<string | null>(null);
  const words = $derived(runner === null ? null : runnerWords(runner));

  async function load(): Promise<void> {
    const read = await bots.api.runner();
    if (read.ok) runner = read.value;
    problem = read.ok ? null : read.error.message;
  }

  $effect(() => {
    void load();
  });
</script>

<!-- What the runner of the hub can do now for one program (K12, R-772). -->
{#if words !== null && runner !== null}
  <div class="fact" class:off={!words.ready}>
    <strong>{words.title}</strong>
    {#if words.detail !== null}<span>{words.detail}</span>{/if}
    <span class="quiet">{programName(program)}: {[programWords(runner, program), sizeWords(runner)].filter((each) => each !== null).join(' · ')}</span>
  </div>
{/if}
{#if problem !== null}<p role="status">{problem}</p>{/if}

<style>
  .fact {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-sm);
  }

  .fact.off strong {
    color: var(--status-warning-text);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  .quiet {
    color: var(--text-secondary);
  }

  p {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
