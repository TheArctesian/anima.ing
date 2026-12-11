<script lang="ts">
  import './phone.css';
  import BotForm from '../../bots/form/BotForm.svelte';
  import BotActions from './BotActions.svelte';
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
  Home and the editor share one sheet at a time.
-->
{#if bots !== undefined && bots.loaded && (rows.length > 0 || bots.problem === null)}
  <h2 class="section">Bots<span class="count">{rows.length}</span>
    <button type="button" class="add" aria-label="New bot" onclick={() => { bots.editing = 'new'; }}><CodeIcon name="plus" size="lg" /></button>
  </h2>
  <BotForm {bots} solid />
  <ul aria-label="Bots">
    {#each rows as row (row.id)}
      <li>
        <button type="button" class:quiet={row.quiet} onclick={() => bots.open(row.id)}>
          <span class="mark" class:working={row.end.kind === 'working'} aria-hidden="true">{row.name.slice(0, 1).toUpperCase()}</span>
          <span class="labels"><strong>{row.name}</strong><span class="meta">{row.line}</span></span>
          <span class="end" class:working={row.end.kind === 'working'} class:attention={row.attention}>
            {#if row.end.kind === 'working'}<i></i>Running<span class="spoken"> {row.end.count} workers</span>{:else if row.end.kind === 'time'}<CodeIcon name="chevron-right" />{:else}{row.end.text}{/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {#if bots.bot !== undefined && bots.editing === null}
    {@const bot = bots.bot}
    <Modal open title={bot.name} onClose={() => bots.close()} preset="md" solid dismissible>
      <div class="phone-bot-home">
      <BotHome {bots} {bot} onconfirm={() => (confirming = true)} />
      {#key bot.id}
        <BotActions {bots} {bot} />
      {/key}
      </div>
    </Modal>
    <TermsDialog {bots} {bot} open={confirming} onClose={() => (confirming = false)} />
  {/if}
{/if}

<style>
  .section, .end, .add { display: flex; align-items: center; }
  .section {
    gap: var(--space-2);
    margin: var(--space-5) 0 var(--space-1);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }
  .count, .end, .meta { color: var(--text-secondary); font-size: var(--text-sm); font-weight: var(--weight-regular); }
  button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
    min-block-size: var(--target-min-touch);
  }
  .add { margin-inline-start: auto; inline-size: var(--target-min-touch); justify-content: center; color: var(--accent); }
  ul { margin: 0; padding: 0 var(--space-4); list-style: none; background: var(--surface-base); border-radius: var(--space-5); }
  li button {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-3);
    inline-size: 100%;
    padding: var(--space-4) 0;
    text-align: start;
  }
  li + li { position: relative; }
  li + li::before {
    position: absolute;
    content: '';
    inset-inline: calc(var(--space-10) + var(--space-3)) 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }
  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--space-10);
    block-size: var(--space-10);
    border-radius: var(--space-3);
    background: var(--surface-raised);
    color: var(--text);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }
  .mark.working { background: var(--accent-tint); color: var(--accent); }
  .labels { display: grid; gap: var(--space-1); min-inline-size: 0; }
  strong { font-size: var(--text-lg); font-weight: var(--weight-medium); letter-spacing: var(--tracking-display); }
  strong, .meta { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .end { gap: var(--space-1); font-variant-numeric: tabular-nums; }
  .end.working { color: var(--status-up-text); }
  .end i { inline-size: var(--space-1); block-size: var(--space-1); border-radius: var(--radius-pill); background: currentcolor; }
  .end.attention { color: var(--status-warning-text); }
  .quiet .mark { color: var(--text-secondary); }
  .spoken { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
