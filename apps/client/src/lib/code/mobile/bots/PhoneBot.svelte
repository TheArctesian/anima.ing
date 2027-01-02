<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { useHub } from '$lib/hub/context';
  import { BotAccount } from '../../accounts/bot.svelte';
  import { needsSignIn, wantedOf } from '../../accounts/choice';
  import type { Bot } from '../../bots/api';
  import type { BotsState } from '../../bots/bots.svelte';
  import BotHome from '../../bots/home/BotHome.svelte';
  import TermsDialog from '../../bots/page/TermsDialog.svelte';
  import BotActions from './BotActions.svelte';

  const { bots, bot }: { bots: BotsState; bot: Bot } = $props();
  let confirming = $state(false);
  // The owner makes the sheet again for each bot.
  const account = untrack(() => new BotAccount(useHub(), bots, () => bot));
  onMount(() => void account.menu.load());

  const edit = (): void => { bots.editing = bot.id; };
</script>

{#snippet repair()}
  {#if account.lost}
    <div class="repair">
      {#if account.standIn !== undefined}
        {@const next = account.standIn}
        <FormButton tone="primary" busy={account.busy} onclick={() => void account.change(wantedOf(next))}>Use {next.label}</FormButton>
      {/if}
      {#if account.standIn === undefined || account.held.length > 1}<FormButton onclick={edit}>Choose another</FormButton>{/if}
    </div>
  {/if}
  {#if account.problem !== null}<p role="alert">{account.problem}</p>{/if}
{/snippet}

{#snippet row()}
  {#if account.chosen !== undefined && account.held.length > 1}
    <section class="account" aria-label="Account">
      <span><span class="name">Account</span>{account.chosen.label}{account.wanted === null ? ', the default' : ''}{#if needsSignIn(account.chosen)}<span class="warn">Needs {account.chosen.kind === 'API_KEY' ? 'a new key' : 'a new sign-in'}</span>{/if}</span>
      <FormButton size="sm" onclick={edit}>Change</FormButton>
    </section>
  {/if}
{/snippet}

<!-- The sheet of one bot on the phone (THR-282): its Home, its account, then Edit bot and Pause or Resume. -->
<Modal open title={bot.name} onClose={() => bots.close()} preset="md" solid dismissible>
  <div class="phone-bot-home">
    <BotHome {bots} {bot} lost={account.lost} {repair} account={row} onconfirm={() => (confirming = true)} />
    <BotActions {bots} {bot} />
  </div>
</Modal>
<TermsDialog {bots} {bot} open={confirming} onClose={() => (confirming = false)} />

<style>
  .repair {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-inline: var(--space-4);
  }

  .account {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    margin-block: var(--space-2);
    padding-inline: var(--space-4);
  }

  .account > span {
    display: grid;
    flex: 1;
    min-inline-size: 0;
  }

  .name {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .warn {
    color: var(--status-warning-text);
    font-size: var(--text-sm);
  }

  .repair :global(button),
  .account :global(button) {
    min-block-size: var(--target-min-touch);
  }

  p {
    margin: 0;
    padding-inline: var(--space-4);
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
