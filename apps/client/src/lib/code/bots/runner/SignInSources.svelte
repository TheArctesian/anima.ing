<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { AgentThreadLaunchProgram, SignInSource } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { refusalWords } from '../bots.svelte';
  import { type SourceChoice, sourceChoices } from './sources';

  interface Props {
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    name: string;
    /** After a copy: the owner reads the copies of the hub again. */
    onCopied: () => Promise<void>;
  }

  const { bots, program, name, onCopied }: Props = $props();
  let sources = $state.raw<readonly SignInSource[] | null>(null);
  let problem = $state<string | null>(null);
  let chosen = $state<SourceChoice | null>(null);
  const choices = $derived(sources === null ? [] : sourceChoices(sources, program, name, bots.nodes));

  async function load(): Promise<void> {
    const read = await bots.api.sources(program);
    if (read.ok) sources = read.value;
    problem = read.ok ? null : refusalWords(read);
  }

  $effect(() => {
    void load();
  });
</script>

<!-- The chooser of the node from which the hub copies the sign-in of a program (THR-264, K8 Section 14, R-770). -->
<div class="sources">
  {#if sources !== null && choices.length === 0}
    <span>You can also copy a sign-in from a computer. No node reports {name} yet: sign in to {name} on a node that runs the Anima daemon.</span>
  {:else}
    <span>Or copy the sign-in from a node where you are signed in to {name}:</span>
    <ul>
      {#each choices as choice (choice.device)}
        <li class:off={!choice.enabled}>
          <span class="node">{choice.node}</span>
          {#if choice.reason !== null}<span class="reason">{choice.reason}</span>{/if}
          <FormButton size="sm" aria-disabled={!choice.enabled} onclick={() => (chosen = choice)}>Copy</FormButton>
        </li>
      {/each}
    </ul>
  {/if}
  {#if problem !== null}<p class="problem" role="status">{problem}</p>{/if}
</div>

<ConfirmModal
  open={chosen !== null}
  title="Copy the sign-in to the hub"
  body={`The hub asks ${chosen?.node ?? 'the node'} for its ${name} sign-in and keeps a sealed copy. Each bot on the hub with ${name} uses it. The hub waits at most 20 seconds.`}
  confirmLabel="Copy"
  onCancel={() => (chosen = null)}
  onConfirm={async () => {
    const result = await bots.api.copySignIn(program, chosen?.device ?? '');
    if (result.ok) {
      chosen = null;
      await Promise.all([onCopied(), bots.load()]);
    }
    return result;
  }}
/>

<style>
  .sources {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--space-1) var(--space-3);
    align-items: center;
  }

  li.off .node,
  .reason {
    color: var(--text-secondary);
  }

  .reason {
    grid-column: 1;
    font-size: var(--text-sm);
  }

  li :global(button) {
    grid-row: 1 / span 2;
    grid-column: 2;
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
