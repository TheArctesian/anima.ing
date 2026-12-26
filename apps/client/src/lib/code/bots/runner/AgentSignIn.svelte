<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '../api';
  import type { BotsState } from '../bots.svelte';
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

  async function copied(): Promise<void> {
    again = false;
    await signIns.load();
  }
</script>

<!-- The copy of the sign-in of one program on the hub (THR-264, ITG-012). -->
<div class="sign-in">
  {#if signIns.list === null}
    <p role="status">{signIns.problem ?? 'Reading the sign-ins of the hub…'}</p>
  {:else if signIn === undefined}
    <strong>The hub has no copy of the {name} sign-in</strong>
    <p>Bots and sessions on the hub need one. Your computers use the sign-in that they have.</p>
    <SignInSources {bots} {program} {name} onCopied={copied} />
  {:else}
    <strong>Copied from {bots.nodes.get(signIn.deviceId) ?? 'a node'}</strong>
    <p>{new Date(signIn.copiedAt).toLocaleString()}</p>
    <div class="acts">
      <FormButton size="sm" aria-expanded={again} onclick={() => (again = !again)}>Copy again</FormButton>
      <FormButton size="sm" tone="danger" onclick={() => (removing = true)}>Remove the copy</FormButton>
    </div>
    {#if again}<SignInSources {bots} {program} {name} onCopied={copied} />{/if}
  {/if}
</div>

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
