<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import AccountChip from '../../accounts/AccountChip.svelte';
  import AccountNote from '../../accounts/AccountNote.svelte';
  import type { BotAccount } from '../../accounts/bot.svelte';
  import { hasChoice, needsSignIn, rowWords } from '../../accounts/choice';
  import type { AgentThreadLaunchProgram } from '../api';
  import { VENDORS } from '../runner/own/vendors';

  interface Props {
    account: BotAccount;
    program: AgentThreadLaunchProgram;
    nodes: ReadonlyMap<string, string>;
  }

  const { account, program, nodes }: Props = $props();
  const { menu } = $derived(account);
  const name = $derived(programName(program));
  const held = $derived(account.held);
  const chosen = $derived(account.chosen);
  const title = $derived(chosen === undefined ? 'This bot has no account' : held.length === 1 ? `The hub runs it with your ${name} account` : `The hub runs it with ${chosen.label}`);
  const detail = $derived(chosen === undefined ? 'It starts nothing until it has one.'
    : account.wanted === null && held.length > 1 ? `The default account of ${name}` : rowWords(chosen, { nodes, vendor: VENDORS[program].name, now: new Date() }));
</script>

<!-- The account of a bot on the hub, and the menu that changes it (THR-342). One account shows no menu. -->
<div class="row">
  <span class="words" class:off={chosen === undefined || needsSignIn(chosen)}><strong>{title}</strong><span class="quiet">{detail}</span></span>
  {#if hasChoice(held, account.wanted) || account.lost}
    <AccountChip {menu} {program} {held} wanted={account.wanted} {nodes} takes={false} disabled={account.busy} onpick={(wanted) => { void account.change(wanted); }} />
  {/if}
</div>
{#if held.length > 1}<AccountNote {menu} {program} {held} wanted={account.wanted} {nodes} />{/if}
{#if account.problem !== null}<p role="alert">{account.problem}</p>{/if}

<style>
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  strong {
    font-weight: var(--weight-medium);
  }

  .off strong {
    color: var(--status-warning-text);
  }

  .quiet {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  p {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
