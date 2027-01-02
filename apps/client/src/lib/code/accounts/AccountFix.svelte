<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import KeyForm from '$lib/integrations/agents/KeyForm.svelte';
  import type { AgentThreadLaunchProgram } from '../bots/api';
  import OwnSignInFlow from '../bots/runner/own/OwnSignInFlow.svelte';
  import { VENDORS } from '../bots/runner/own/vendors';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import type { AgentAccount } from './choice';
  import type { AccountMenu } from './menu.svelte';

  interface Props {
    menu: AccountMenu;
    account: AgentAccount;
    program: AgentThreadLaunchProgram;
    /** The hub has the new sign-in or key, and the accounts are read again. */
    onfixed: () => void;
  }

  const { menu, account, program, onfixed }: Props = $props();
  const name = $derived(programName(program));
  const api = $derived(menu.accounts.api);

  async function read(): Promise<void> {
    await menu.load();
    onfixed();
  }

  /** The list that had the focus is gone. The menu can stand in the form of a bot, which must not take the submit of this step. */
  function step(node: HTMLElement): () => void {
    if (!node.contains(document.activeElement)) node.focus();
    const keep = (event: Event): void => { event.stopPropagation(); };
    node.addEventListener('submit', keep);
    return () => { node.removeEventListener('submit', keep); };
  }
</script>

<!-- The repair of one account inside the menu, so that the draft behind it stays (THR-348). -->
<div class="step" tabindex="-1" role="group" aria-label="Repair {account.label}" {@attach step}>
  <button type="button" class="pick-back" onclick={() => { menu.leave(); }}><CodeIcon name="chevron-left" />Accounts</button>
  {#if account.kind === 'API_KEY'}
    <strong>A new key for {account.label}</strong>
    <KeyForm {program} vendor={VENDORS[program].name} oncancel={() => { menu.leave(); }} onsave={async (key) => {
      const answer = await api.saveKey(program, key, { account: account.id });
      if (answer.ok) await read();
      return answer;
    }} />
  {:else}
    <strong>Sign in again to {account.label}</strong>
    <OwnSignInFlow {program} {name} api={api.signIn({ account: account.id })} begun={menu.visit} replaces onSignedIn={read} />
  {/if}
</div>

<style>
  .step {
    display: grid;
    gap: var(--space-3);
    justify-items: stretch;
    padding: var(--space-1);
    overflow-y: auto;
    font-size: var(--text-sm);
  }

  .step:focus-visible {
    outline: none;
  }

  .pick-back {
    justify-self: start;
  }

  strong {
    font-weight: var(--weight-medium);
  }
</style>
