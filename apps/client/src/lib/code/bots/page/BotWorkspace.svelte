<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import ChatColumn from '../../chat/ChatColumn.svelte';
  import WorkspacePanel from '../../chat/workspace/WorkspacePanel.svelte';
  import TopBand from '../../shell/TopBand.svelte';
  import type { BotsState } from '../bots.svelte';
  import BotHome from '../home/BotHome.svelte';
  import BotPage from './BotPage.svelte';

  interface Props {
    bots: BotsState;
    /** The list of threads is hidden: the band starts after its toggle, as the band of a thread does. */
    inset: boolean;
  }

  const { bots, inset }: Props = $props();
  let panelWidth = $state<number>();
  let confirming = $state(false);
</script>

<!--
  An open bot on the Code page (mockup code-bots, version 6): its page in the chat column, and its Home in the right
  panel under one tab named for the bot (THR-277). A row of the section Bots opens it; a thread row closes it.
-->
{#if bots.bot !== undefined}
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
    {#key bot.id}<BotPage {bots} {bot} bind:confirming />{/key}
    {#snippet changes()}
      <WorkspacePanel tabs={['home']} active="home" onselect={() => undefined} onresize={(width) => (panelWidth = width)} labelOf={() => bot.name}>
        {#snippet surface()}<BotHome {bots} {bot} onconfirm={() => (confirming = true)} />{/snippet}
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
