<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ChatColumn from '../../chat/ChatColumn.svelte';
  import WorkspacePanel from '../../chat/workspace/WorkspacePanel.svelte';
  import TopBand from '../../shell/TopBand.svelte';
  import type { Bot } from '../api';
  import type { BotsState } from '../bots.svelte';
  import BotHome from '../home/BotHome.svelte';
  import { untrack } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { usePage } from '$lib/page/workspace/context';
  import { BotAccount } from '../../accounts/bot.svelte';
  import BotPage from './BotPage.svelte';

  interface Props {
    bots: BotsState;
    /** The list of threads is hidden: the band starts after its toggle, as the band of a thread does. */
    inset: boolean;
  }

  const { bots, inset }: Props = $props();
  let panelWidth = $state<number>();
  let confirming = $state(false);
  const hub = useHub();
  const page = usePage();
  const chosen = $derived(bots.chosen);
  // Each bot has its own account and its own open menu.
  const account = $derived.by(() => {
    void chosen;
    return untrack(() => (bots.bot === undefined ? null : accountOf(bots.bot)));
  });

  function accountOf(first: Bot): BotAccount {
    return new BotAccount(hub, bots, () => bots.bot ?? first);
  }

  // The page stays mounted while the person is in Settings, so each return reads the accounts again.
  $effect(() => {
    if (page.active) void account?.menu.load();
  });
</script>

<!--
  An open bot on the Code page (mockup code-bots, version 6): its page in the chat column, and its Home in the right
  panel under one tab named for the bot (THR-277). A row of the section Bots opens it; a thread row closes it.
-->
{#if bots.bot !== undefined && account !== null}
  {@const bot = bots.bot}
  <ChatColumn {panelWidth}>
    {#snippet header()}
      <div class="head" class:inset>
        <TopBand clearsWindowControls>
          <p class="name">Bots / <strong>{bot.name}</strong></p>
          {#snippet end()}<FormButton size="sm" tone="ghost" onclick={() => bots.close()}>Close</FormButton>{/snippet}
        </TopBand>
      </div>
    {/snippet}
    {#key bot.id}<BotPage {bots} {bot} {account} bind:confirming />{/key}
    {#snippet changes()}
      <WorkspacePanel tabs={['home']} active="home" onselect={() => undefined} onresize={(width) => (panelWidth = width)} labelOf={() => bot.name}>
        {#snippet surface()}<BotHome {bots} {bot} lost={account.lost} onconfirm={() => (confirming = true)} />{/snippet}
      </WorkspacePanel>
    {/snippet}
  </ChatColumn>
{/if}

<style>
  .head.inset :global([data-code-band]) {
    padding-inline-start: calc(var(--space-3) * 2 + var(--control-sm) + var(--code-mode-space, 0px));
  }

  .name {
    margin: 0;
    overflow: hidden;
    color: var(--code-quiet-text);
    font-size: var(--text-sm);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name strong {
    color: var(--text);
    font-weight: var(--weight-medium);
  }
</style>
