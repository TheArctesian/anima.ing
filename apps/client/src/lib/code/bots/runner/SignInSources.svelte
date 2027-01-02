<script lang="ts">
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import PanelSummary from '$lib/forms/disclosure/PanelSummary.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { AgentThreadLaunchProgram, SignInSource } from '../api';
  import type { HubResult } from '$lib/hub/hub';
  import type { BotsState } from '../bots.svelte';
  import { refusalWords } from '../bots.svelte';
  import { type SourceChoice, sourceChoices } from './sources';

  interface Props {
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    name: string;
    /** After a copy: the owner reads the copies of the hub again. */
    onCopied: () => Promise<void>;
    /** Makes an account of the copy (IT-10). Without it, the copy is the one sign-in of the program. */
    copy?: ((source: SourceChoice) => Promise<HubResult<unknown>>) | undefined;
  }

  const { bots, program, name, onCopied, copy }: Props = $props();
  let sources = $state.raw<readonly SignInSource[] | null>(null);
  let problem = $state<string | null>(null);
  let chosen = $state<SourceChoice | null>(null);
  const choices = $derived(sources === null ? [] : sourceChoices(sources, program, name, bots.nodes));
  const able = $derived(choices.filter((choice) => choice.enabled));
  const unable = $derived(choices.filter((choice) => !choice.enabled));

  async function load(): Promise<void> {
    const read = await bots.api.sources(program);
    if (read.ok) sources = read.value;
    problem = read.ok ? null : refusalWords(read);
  }

  $effect(() => {
    void load();
  });
</script>

<!-- The computers from which the hub can copy the sign-in of a program (THR-264, K8 Section 14, R-770). -->
<div class="sources">
  {#if problem !== null}
    <p class="problem" role="alert">{problem}</p>
    <div><FormButton size="sm" onclick={() => void load()}>Try again</FormButton></div>
  {:else if sources === null}
    <p role="status">Asking your computers…</p>
  {:else if choices.length === 0}
    <p>No computer reports {name}. Sign in to it on a computer that runs the Anima daemon.</p>
  {/if}
  {#if able.length > 0}
    <ul>
      {#each able as choice (choice.device)}
        <li><span>{choice.node}</span><FormButton size="sm" onclick={() => (chosen = choice)}>Copy</FormButton></li>
      {/each}
    </ul>
  {/if}
  {#if unable.length > 0}
    <details>
      <PanelSummary label="{unable.length} {unable.length === 1 ? 'computer' : 'computers'} cannot give a sign-in" />
      <ul>
        {#each unable as choice (choice.device)}
          <li class="off">
            <span>{choice.node}</span>
            {#if choice.command === null}<p>{choice.reason}</p>{:else}<CopyText label={choice.reason ?? ''} text={choice.command} />{/if}
          </li>
        {/each}
      </ul>
    </details>
  {/if}
</div>

<ConfirmModal
  open={chosen !== null}
  title="Copy the sign-in to the hub"
  body={`The hub asks ${chosen?.node ?? 'the node'} for its ${name} sign-in and keeps a sealed copy.${copy === undefined ? ` Each bot on the hub with ${name} uses it.` : ''} The hub waits at most 20 seconds.`}
  confirmLabel="Copy"
  onCancel={() => (chosen = null)}
  onConfirm={async () => {
    if (chosen === null) return { ok: true, value: null };
    const result = await (copy?.(chosen) ?? bots.api.copySignIn(program, chosen.device));
    if (result.ok) {
      chosen = null;
      await Promise.all([onCopied(), bots.load()]);
    }
    return result;
  }}
/>

<style>
  .sources,
  ul {
    display: grid;
    gap: var(--space-2);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--surface-base);
  }

  li.off {
    display: grid;
    justify-content: stretch;
    gap: var(--space-1);
  }

  li > span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .problem {
    color: var(--status-down-text);
  }
</style>
