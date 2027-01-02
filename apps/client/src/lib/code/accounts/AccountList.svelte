<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { AgentThreadLaunchProgram } from '../bots/api';
  import { VENDORS } from '../bots/runner/own/vendors';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import '../pickers/options.css';
  import { accountFor, type AgentAccount, fixWords, inOrder, needsSignIn, rowWords, type Wanted, wantedOf } from './choice';
  import type { AccountMenu } from './menu.svelte';

  interface Props {
    menu: AccountMenu;
    program: AgentThreadLaunchProgram;
    held: readonly AgentAccount[];
    wanted: Wanted;
    nodes: ReadonlyMap<string, string>;
    onpick: (wanted: Wanted) => void;
  }

  const { menu, program, held, wanted, nodes, onpick }: Props = $props();
  const chosen = $derived(accountFor(held, wanted));
  const rows = $derived(inOrder(held));
  const broken = $derived(rows.filter(needsSignIn));
  const told = $derived({ nodes, vendor: VENDORS[program].name, now: new Date() });

  /** The step before this list took the focus away with it. */
  function keepFocus(list: HTMLElement): void {
    if (document.activeElement !== null && document.activeElement !== document.body) return;
    (list.querySelector<HTMLElement>('[aria-selected="true"]') ?? list.querySelector<HTMLElement>('button'))?.focus();
  }
</script>

<!-- The accounts of one program (THR-342). One that needs a new sign-in cannot be picked: its row says why and has the repair (THR-345). -->
<div class="accounts" {@attach keepFocus}>
  <div class="pick-list" role="listbox" aria-label="Account">
    {#each rows.filter((account) => !needsSignIn(account)) as account (account.id)}
      <button type="button" class="pick-option" role="option" aria-selected={account.id === chosen?.id} onclick={() => { onpick(wantedOf(account)); }}>
        <span class="pick-mark"><CodeIcon name="user-round" /></span>
        <span class="pick-two"><span class="pick-name">{account.label}</span><span class="pick-sub">{rowWords(account, told)}</span></span>
        {#if account.isDefault}<span class="pick-end">Default</span>{/if}
        {#if account.id === chosen?.id}<span class="pick-check"><CodeIcon name="check" /></span>{/if}
      </button>
    {/each}
  </div>
  {#if broken.length > 0}
    <ul aria-label="Accounts that need you">
      {#each broken as account (account.id)}
        <li class="pick-option">
          <span class="pick-mark"><CodeIcon name="triangle-alert" /></span>
          <span class="pick-two"><span class="pick-name">{account.label}{#if account.isDefault}<span class="default">Default</span>{/if}</span><span class="pick-sub why">{rowWords(account, told)}</span></span>
          <FormButton size="sm" aria-label="{fixWords(account)}: {account.label}" onclick={() => { menu.fix(account, program); }}>{fixWords(account)}</FormButton>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .accounts {
    min-block-size: 0;
    overflow-y: auto;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    box-sizing: border-box;
    cursor: default;
  }

  li.pick-option:hover {
    background: none;
  }

  .pick-sub {
    white-space: normal;
  }

  li .pick-name {
    color: var(--text-secondary);
  }

  .pick-option .why {
    color: var(--status-warning-text);
  }

  .default {
    margin-inline-start: var(--space-2);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  @media (pointer: coarse) {
    .pick-option,
    li :global(button) { min-block-size: var(--target-min-touch); }
  }
</style>
