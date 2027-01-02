<script lang="ts">
  import { resolve } from '$app/paths';
  import type { AgentThreadLaunchProgram } from '../bots/api';
  import { VENDORS } from '../bots/runner/own/vendors';
  import AccountFix from './AccountFix.svelte';
  import AccountList from './AccountList.svelte';
  import AccountNote from './AccountNote.svelte';
  import { accountFor, type AgentAccount, hasChoice, rowWords, type Wanted, wantedOf } from './choice';
  import type { AccountMenu } from './menu.svelte';

  interface Props {
    menu: AccountMenu;
    program: AgentThreadLaunchProgram;
    held: readonly AgentAccount[];
    wanted: Wanted;
    nodes: ReadonlyMap<string, string>;
    disabled: boolean;
    onpick: (wanted: Wanted) => void;
  }

  const { menu, program, held, wanted, nodes, disabled, onpick }: Props = $props();
  const chosen = $derived(accountFor(held, wanted));
  const choice = $derived(hasChoice(held, wanted));

  function pick(next: Wanted): void {
    onpick(next);
    menu.leave();
    menu.open = false;
  }
</script>

<!-- The account of a session on the hub, on the phone (THR-342): one row that opens its list in its place. -->
<section aria-label="Account">
  {#if choice}
    <button type="button" class="account" aria-expanded={menu.open} {disabled} onclick={() => { menu.leave(); menu.open = !menu.open; }}>
      <span>{chosen === undefined ? 'Choose an account' : `Account: ${chosen.label}`}</span>
      <strong>{menu.open ? 'Close' : chosen === undefined ? 'Choose' : 'Change'}</strong>
    </button>
  {:else if chosen !== undefined}
    <p>{rowWords(chosen, { nodes, vendor: VENDORS[program].name, now: new Date() })}</p>
  {/if}
  {#if menu.fixing !== null}
    {@const account = menu.fixing}
    <AccountFix {menu} {account} {program} onfixed={() => { pick(wantedOf(account)); }} />
  {:else if menu.open}
    <AccountList {menu} {program} {held} {wanted} {nodes} onpick={pick} />
  {:else}
    <AccountNote {menu} {program} {held} {wanted} {nodes} />
  {/if}
  {#if menu.open || !choice}<a href={resolve(`/settings?integration=agent-${program}#settings-integrations`)}>Manage accounts in Settings</a>{/if}
</section>

<style>
  section {
    display: grid;
    gap: var(--space-1);
    border-block: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  .account {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    justify-content: space-between;
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .account:disabled {
    color: var(--text-secondary);
    cursor: default;
  }

  span {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  strong {
    flex-shrink: 0;
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    padding-block-start: var(--space-3);
    color: var(--text-secondary);
  }

  a {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--target-min-touch);
    color: var(--text-secondary);
    text-underline-offset: var(--space-1);
  }
</style>
