<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { botsState } from '../../bots/context';
  import BotHome from '../../bots/home/BotHome.svelte';
  import TermsDialog from '../../bots/page/TermsDialog.svelte';
  import { botOrder, botRow } from '../../bots/row';

  const bots = botsState();
  let confirming = $state(false);
  // The read of the bots is optional: a page with no hub shows no section Bots (THR-282).
  $effect(() => bots?.watch());
  const rows = $derived(bots === undefined ? [] : botOrder(bots.list).map((bot) => botRow(bot, { now: bots.moment, zone: bots.zone, nodes: bots.nodes })));
</script>

<!--
  The section Bots of the phone (THR-282; mockup code-bots, the phone Code tab): after Needs you, one row for each bot.
  A row opens the Home of the bot as a sheet; the form and the settings of a bot stay on a computer.
-->
{#if bots !== undefined && rows.length > 0}
  <h2 class="section">Bots<span class="count">{rows.length}</span></h2>
  <ul aria-label="Bots">
    {#each rows as row (row.id)}
      <li>
        <button type="button" class:quiet={row.quiet} onclick={() => bots.open(row.id)}>
          <span class="mark"><CodeIcon name="bot" size="md" /></span>
          <span class="labels"><strong>{row.name}</strong><span class="meta">{row.line}</span></span>
          <span class="end" class:attention={row.attention}>
            {#if row.end.kind === 'working'}<CodeIcon name="loader-circle" size="sm" />{row.end.count}<span class="spoken"> workers</span>{:else}{row.end.text}{/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {#if bots.bot !== undefined}
    {@const bot = bots.bot}
    <Modal open title={bot.name} onClose={() => bots.close()} preset="md" dismissible>
      <BotHome {bots} {bot} onconfirm={() => (confirming = true)} />
    </Modal>
    <TermsDialog {bots} {bot} open={confirming} onClose={() => (confirming = false)} />
  {/if}
{/if}

<style>
  .section {
    display: flex;
    align-items: center;
    margin: var(--space-4) 0 var(--space-1);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .count {
    margin-inline-start: auto;
    font-weight: var(--weight-regular);
    font-variant-numeric: tabular-nums;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  button {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    min-block-size: var(--target-min-touch);
    padding: var(--space-3) 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--control-sm);
    block-size: var(--control-sm);
    color: var(--text-secondary);
  }

  .labels {
    display: grid;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  strong {
    overflow: hidden;
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-md);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .end {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    color: var(--text-secondary);
    font-size: var(--text-xs);
    font-variant-numeric: tabular-nums;
  }

  .end.attention {
    color: var(--status-warning-text);
  }

  .quiet strong {
    color: var(--text-secondary);
  }

  .spoken {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
