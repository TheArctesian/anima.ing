<script lang="ts">
  import PanelSummary from '$lib/forms/disclosure/PanelSummary.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '../api';
  import type { BotsState } from '../bots.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import OwnSignInFlow from './own/OwnSignInFlow.svelte';
  import type { Visit } from './own/visit';
  import { placeOf } from './runner';
  import type { HubSignIns } from './sign-ins.svelte';
  import SignInSources from './SignInSources.svelte';

  interface Props {
    bots: BotsState;
    signIns: HubSignIns;
    program: AgentThreadLaunchProgram;
    /** The click that led here started the sign-in already. */
    begun?: Visit | undefined;
    opener?: (() => LinkOpening) | undefined;
    /** The hub had no sign-in of this program, and has one now. */
    onsigned?: () => void;
  }

  const { bots, signIns, program, begun, opener, onsigned }: Props = $props();
  let removing = $state(false);
  let copying = $state(false);
  const signIn = $derived(signIns.list?.find((each) => each.program === program));
  const name = $derived(programName(program));

  const own = $derived(signIn?.deviceId === null);

  async function changed(): Promise<void> {
    const first = signIn === undefined;
    await Promise.all([signIns.load(), bots.load()]);
    if (first) onsigned?.();
  }

  async function copied(): Promise<void> {
    const first = signIn === undefined;
    copying = false;
    await signIns.load();
    if (first) onsigned?.();
  }
</script>

<!-- The sign-in of one program on the hub: its own, or a copy from a computer (THR-264, ITG-012, IT-3, IT-9). -->
<div class="sign-in">
  {#if signIns.list === null}
    <p role="status">{signIns.problem ?? 'Reading the sign-ins of the hub…'}</p>
  {:else}
    {#if signIn !== undefined}
      <div class="account">
        <div class="words">
          <strong>{placeOf(signIn, bots.nodes)}</strong>
          <p>{new Date(signIn.copiedAt).toLocaleString()}</p>
        </div>
        <FormButton size="sm" tone="danger" onclick={() => (removing = true)}>{own ? 'Remove the sign-in' : 'Remove the copy'}</FormButton>
      </div>
    {:else}
      <p>Your bots and sessions on the hub use this sign-in. Your computers keep their own.</p>
    {/if}
    {#key program}
      <OwnSignInFlow {program} {name} {begun} {opener} replaces={signIn !== undefined} onSignedIn={changed} />
      <details bind:open={copying}>
        <PanelSummary label={signIn === undefined || own ? 'Copy from a computer' : 'Copy again'} />
        {#if copying}<SignInSources {bots} {program} {name} onCopied={copied} />{/if}
      </details>
    {/key}
  {/if}
</div>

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
    display: grid;
    gap: var(--space-3);
    font-size: var(--text-sm);
  }

  .account {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--surface-base);
  }

  .words {
    flex: 1 1 calc(var(--space-16) * 2.5);
    min-inline-size: 0;
  }

  strong {
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  details[open] {
    display: grid;
    gap: var(--space-2);
  }
</style>
