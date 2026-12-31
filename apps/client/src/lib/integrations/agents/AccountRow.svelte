<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '$lib/code/bots/api';
  import type { BotsState } from '$lib/code/bots/bots.svelte';
  import OwnSignInFlow from '$lib/code/bots/runner/own/OwnSignInFlow.svelte';
  import { VENDORS } from '$lib/code/bots/runner/own/vendors';
  import { beginVisit, type Visit } from '$lib/code/bots/runner/own/visit';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import SplitButton from '$lib/forms/split/SplitButton.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { LinkOpening } from '$lib/sources/connect/browser';
  import { type Action, ACTION_WORDS, actionsOf, type AgentAccount, holdWords, removalWords, stateWords } from './account';
  import type { AgentAccounts } from './accounts.svelte';
  import KeyForm from './KeyForm.svelte';
  import RenameForm from './RenameForm.svelte';

  interface Props {
    accounts: AgentAccounts;
    account: AgentAccount;
    /** The other accounts of the program. With none, the row shows no name and no default (THR-342). */
    others: readonly AgentAccount[];
    bots: BotsState;
    program: AgentThreadLaunchProgram;
    now: Date;
    opener?: (() => LinkOpening) | undefined;
  }

  const { accounts, account, others, bots, program, now, opener }: Props = $props();
  /** The action that the row asks something for. */
  let doing = $state.raw<Exclude<Action, 'test'> | null>(null);
  let line: HTMLElement | undefined = $state();
  let visit = $state.raw<Visit | undefined>();
  const name = $derived(programName(program));
  const vendor = $derived(VENDORS[program].name);
  const several = $derived(others.length > 0);
  const actions = $derived(actionsOf(account, (action) => accounts.can(action, program)));
  const spoken = (action: Action): string => (several ? `${ACTION_WORDS[action]}: ${account.label}` : ACTION_WORDS[action]);
  const from = $derived(bots.nodes.get(account.deviceId ?? '') ?? 'the computer');
  const note = $derived(accounts.notes[account.id]);

  const close = (): void => { doing = null; };

  /** The form was in the row, so the focus goes back to the button of the row. */
  function leave(): void {
    close();
    line?.querySelector('button')?.focus();
  }

  /** Inside the click: a browser opens the page of the vendor only from there. */
  function start(action: Action): void {
    if (action === 'test') {
      void accounts.test(account);
      return;
    }
    if (action === 'sign-in') visit = beginVisit(program, opener);
    doing = action;
  }

  async function then<T>(change: Promise<HubResult<T>>): Promise<HubResult<T>> {
    const answer = await change;
    if (answer.ok) {
      if (doing === 'key' || doing === 'rename' || doing === 'sign-in') leave();
      else close();
      await Promise.all([accounts.load(), bots.load()]);
    }
    return answer;
  }
</script>

<li>
  <div class="line" bind:this={line}>
    <div class="words">
      {#if several}<strong>{account.label}{#if account.isDefault}<span class="default">Default</span>{/if}</strong>{/if}
      <p class:bad={account.state === 'NEEDS_SIGN_IN'} role="status">{stateWords(account, { nodes: bots.nodes, vendor, now })}</p>
      <p>{holdWords(account, bots.nodes)}</p>
      {#if note !== undefined}<p role="status">{note}</p>{/if}
    </div>
    <SplitButton
      label={account.testing ? 'Testing…' : ACTION_WORDS[actions.main]}
      mainLabel={account.testing ? undefined : spoken(actions.main)}
      menuLabel={several ? `More for ${account.label}` : 'More for this account'}
      tone={account.state === 'NEEDS_SIGN_IN' ? 'primary' : 'secondary'}
      choices={actions.more.map((action) => ({ id: action, label: ACTION_WORDS[action] }))}
      onMain={() => { if (!account.testing) start(actions.main); }}
      onChoose={(choice) => { start(choice.id as Action); }}
    />
  </div>
  {#if doing === 'sign-in'}
    <OwnSignInFlow {program} {name} api={accounts.api.signIn({ account: account.id })} begun={visit} {opener} replaces onSignedIn={async () => { await then(Promise.resolve({ ok: true, value: null })); }} />
    <div><FormButton size="sm" tone="ghost" onclick={leave}>Close</FormButton></div>
  {:else if doing === 'key' && accounts.api.key !== null}
    {@const key = accounts.api.key}
    <KeyForm {program} {vendor} oncancel={leave} onsave={(value) => then(key.save(program, value, { account: account.id }))} />
  {:else if doing === 'rename'}
    <RenameForm {account} {others} oncancel={leave} onsave={(label) => then(accounts.api.rename(account.id, label))} />
  {/if}
</li>

<ConfirmModal
  open={doing === 'copy'}
  title="Copy the sign-in again"
  body={`The hub asks ${from} for its ${name} sign-in. The name and the bots of this account stay. The hub waits at most 20 seconds.`}
  confirmLabel="Copy again"
  onCancel={close}
  onConfirm={() => then(accounts.api.copy(program, account.deviceId ?? '', { account: account.id }))}
/>
<ConfirmModal
  open={doing === 'default'}
  title={`Make ${account.label} the default`}
  body="Each bot and session with no account of its own uses it from its next run. A run that is on now keeps its account."
  confirmLabel="Make default"
  onCancel={close}
  onConfirm={() => then(accounts.api.setDefault(account.id))}
/>
<ConfirmModal
  open={doing === 'remove'}
  title={several ? `Remove ${account.label}` : `Remove the ${name} account`}
  body={removalWords(account, others.length)}
  confirmLabel="Remove"
  onCancel={close}
  onConfirm={() => then(accounts.api.remove(account.id))}
/>

<style>
  li {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3);
    border-radius: var(--radius-control);
    background: var(--surface-base);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2) var(--space-3);
  }

  .words {
    display: grid;
    flex: 1 1 calc(var(--space-16) * 2.5);
    gap: var(--space-1);
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  strong {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .default {
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-overlay);
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  p {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .bad { color: var(--status-down-text); }
</style>
