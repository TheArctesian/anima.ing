<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram, HubRunner, HubSignIn } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { refusalWords } from '../bots.svelte';
  import { programWords, runnerWords, sizeWords } from './runner';
  import SignInSources from './SignInSources.svelte';

  interface Props {
    bots: BotsState;
    program: AgentThreadLaunchProgram;
  }

  const { bots, program }: Props = $props();
  let runner = $state.raw<HubRunner | null>(null);
  let signIns = $state.raw<readonly HubSignIn[] | null>(null);
  let problem = $state<string | null>(null);
  let removing = $state(false);
  const words = $derived(runner === null ? null : runnerWords(runner));
  const signIn = $derived(signIns?.find((each) => each.program === program));
  const name = $derived(programName(program));

  async function load(): Promise<void> {
    const [readRunner, readSignIns] = await Promise.all([bots.api.runner(), bots.api.signIns()]);
    if (readRunner.ok) runner = readRunner.value;
    if (readSignIns.ok) signIns = readSignIns.value;
    problem = !readRunner.ok ? readRunner.error.message : !readSignIns.ok ? refusalWords(readSignIns) : null;
  }

  $effect(() => {
    void load();
  });
</script>

<!-- The place "the hub" of a bot: its runner (K12, R-772) and the copy of the sign-in of its program (THR-264). -->
<section class="place" aria-label="The hub as the place of this bot">
  {#if words !== null && runner !== null}
    <div class="fact" class:off={!words.ready}>
      <strong>{words.title}</strong>
      {#if words.detail !== null}<span>{words.detail}</span>{/if}
      <span class="quiet">{name}: {programWords(runner, program)}{#if sizeWords(runner) !== null} · {sizeWords(runner)}{/if}</span>
    </div>
  {/if}
  {#if signIns !== null}
    <div class="fact" class:off={signIn === undefined}>
      {#if signIn === undefined}
        <strong>The hub has no copy of the {name} sign-in</strong>
        <span>A bot on the hub runs only with a copy of a sign-in from one of your nodes.</span>
        <SignInSources {bots} {program} {name} onCopied={load} />
      {:else}
        <strong>The hub has a copy of the {name} sign-in</strong>
        <span class="quiet">From {bots.nodes.get(signIn.deviceId) ?? 'a node'} · copied {new Date(signIn.copiedAt).toLocaleString()}</span>
        <span class="acts"><FormButton size="sm" tone="danger" onclick={() => (removing = true)}>Remove the copy</FormButton></span>
      {/if}
    </div>
  {/if}
  {#if problem !== null}<p class="problem" role="status">{problem}</p>{/if}
</section>

<ConfirmModal
  open={removing}
  title="Remove the copy of the sign-in"
  body={`The hub deletes its copy of the ${name} sign-in. Each bot on the hub with ${name} becomes Broken until a node gives a copy again. The sign-in on the node does not change.`}
  confirmLabel="Remove the copy"
  onCancel={() => (removing = false)}
  onConfirm={async () => {
    const result = await bots.api.removeSignIn(program);
    if (result.ok) {
      removing = false;
      await Promise.all([load(), bots.load()]);
    }
    return result;
  }}
/>

<style>
  .place {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .fact {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    font-size: var(--text-sm);
  }

  .fact.off strong {
    color: var(--status-warning-text);
  }

  strong {
    font-weight: var(--weight-medium);
  }

  .quiet {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .acts {
    display: flex;
    justify-content: flex-end;
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
