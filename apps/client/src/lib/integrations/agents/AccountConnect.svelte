<script lang="ts">
  import { untrack } from 'svelte';
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '$lib/code/bots/api';
  import type { BotsState } from '$lib/code/bots/bots.svelte';
  import OwnSignInFlow from '$lib/code/bots/runner/own/OwnSignInFlow.svelte';
  import { VENDORS } from '$lib/code/bots/runner/own/vendors';
  import type { Visit } from '$lib/code/bots/runner/own/visit';
  import SignInSources from '$lib/code/bots/runner/SignInSources.svelte';
  import PanelSummary from '$lib/forms/disclosure/PanelSummary.svelte';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { freeLabel } from './account';
  import type { AgentAccounts } from './accounts.svelte';
  import type { Target } from './api';
  import KeyForm from './KeyForm.svelte';

  interface Props {
    accounts: AgentAccounts;
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    /** The click that led here started the sign-in already. */
    begun?: Visit | undefined;
    opener?: (() => LinkOpening) | undefined;
  }

  const { accounts, bots, program, begun, opener }: Props = $props();
  let copying = $state(false);
  const name = $derived(programName(program));
  const key = $derived(accounts.can('key', program) ? accounts.api.key : null);
  // The person types no name: the first account has nothing beside it, and Rename changes any of them.
  const target = (wanted?: string): Target => {
    const held = accounts.of(program);
    return held.length === 0 && wanted === undefined ? {} : { label: freeLabel(held, wanted) };
  };
  const api = untrack(() => accounts.api.signIn(target()));
  const read = async (): Promise<void> => { await Promise.all([accounts.load(), bots.load()]); };
</script>

<!-- A new account of an agent program: sign in first, the other ways one line below (THR-341, IT-10). The owner makes it again for each program. -->
<div class="connect">
  <p>Your bots and sessions on the hub use this account. Your computers keep their own.</p>
  <OwnSignInFlow {program} {name} {api} {begun} {opener} replaces={false} onSignedIn={read} />
  {#if key !== null}
    <details>
      <PanelSummary label="Use an API key" />
      <KeyForm {program} vendor={VENDORS[program].name} onsave={async (value) => {
        const answer = await key.save(program, value, target());
        if (answer.ok) await read();
        return answer;
      }} />
    </details>
  {/if}
  <details bind:open={copying}>
    <PanelSummary label="Copy from a computer" />
    {#if copying}<SignInSources {bots} {program} {name} copy={(source) => accounts.api.copy(program, source.device, target(source.node))} onCopied={read} />{/if}
  </details>
</div>

<style>
  .connect {
    display: grid;
    gap: var(--space-3);
    font-size: var(--text-sm);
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
