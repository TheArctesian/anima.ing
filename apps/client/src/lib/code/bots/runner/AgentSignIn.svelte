<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '../api';
  import type { BotsState } from '../bots.svelte';
  import OwnSignInFlow from './own/OwnSignInFlow.svelte';
  import { placeOf } from './runner';
  import type { HubSignIns } from './sign-ins.svelte';
  import SignInSources from './SignInSources.svelte';

  interface Props {
    bots: BotsState;
    signIns: HubSignIns;
    program: AgentThreadLaunchProgram;
  }

  const { bots, signIns, program }: Props = $props();
  let removing = $state(false);
  /** The nodes show to replace a copy that the hub has. */
  let again = $state(false);
  const signIn = $derived(signIns.list?.find((each) => each.program === program));
  const name = $derived(programName(program));

  const own = $derived(signIn?.deviceId === null);

  async function changed(): Promise<void> {
    await Promise.all([signIns.load(), bots.load()]);
  }

  async function copied(): Promise<void> {
    again = false;
    await signIns.load();
  }
</script>

<!-- The sign-in of one program on the hub: its own, or a copy from a node (THR-264, ITG-012, IT-3). -->
<div class="sign-in">
  {#if signIns.list === null}
    <p role="status">{signIns.problem ?? 'Reading the sign-ins of the hub…'}</p>
  {:else if signIn === undefined}
    <strong>The hub is not signed in to {name}</strong>
    <p>Bots and sessions on the hub need a sign-in. Your computers use the one that they have.</p>
    {@render flow(false)}
    <SignInSources {bots} {program} {name} onCopied={copied} />
  {:else}
    <strong>{placeOf(signIn, bots.nodes)}</strong>
    <p>{new Date(signIn.copiedAt).toLocaleString()}</p>
    {@render flow(true)}
    <div class="acts">
      <FormButton size="sm" aria-expanded={again} onclick={() => (again = !again)}>{own ? 'Copy from a computer' : 'Copy again'}</FormButton>
      <FormButton size="sm" tone="danger" onclick={() => (removing = true)}>{own ? 'Remove the sign-in' : 'Remove the copy'}</FormButton>
    </div>
    {#if again}<SignInSources {bots} {program} {name} onCopied={copied} />{/if}
  {/if}
</div>

{#snippet flow(replaces: boolean)}
  {#key program}<OwnSignInFlow {program} {name} {replaces} onSignedIn={changed} />{/key}
{/snippet}

<ConfirmModal
  open={removing}
  title={own ? 'Remove the sign-in of the hub' : 'Remove the copy of the sign-in'}
  body={own ? `The hub deletes its ${name} sign-in. Each bot on the hub with ${name} becomes Broken until the hub signs in again.` : `The hub deletes its copy of the ${name} sign-in. Each bot on the hub with ${name} becomes Broken until a node gives a copy again. The sign-in on the node does not change.`}
  confirmLabel={own ? 'Remove the sign-in' : 'Remove the copy'}
  onCancel={() => (removing = false)}
  onConfirm={async () => {
    const result = await bots.api.removeSignIn(program);
    if (result.ok) {
      removing = false;
      await Promise.all([signIns.load(), bots.load()]);
    }
    return result;
  }}
/>

<style>
  .sign-in {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  strong {
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
