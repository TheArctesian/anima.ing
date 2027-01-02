<script lang="ts">
  import type { Snippet } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Bot, BotTrigger } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { homeOf } from '../home';
  import HomeGroup from './HomeGroup.svelte';
  import Strangers from './Strangers.svelte';
  import { usePage } from '$lib/page/workspace/context';

  const panelPage = usePage();

  interface Props {
    bots: BotsState;
    bot: Bot;
    /** Opens the confirmation of the terms; the line "Confirm the terms" shows a button for it. */
    onconfirm?: (() => void) | undefined;
    /** The account of the bot was removed from the hub. */
    lost?: boolean;
    /** The repair of what needs the person, under its lines. */
    repair?: Snippet | undefined;
    /** The account of the bot, before what it starts on. */
    account?: Snippet | undefined;
  }

  const POLL_MS = 30_000;
  const { bots, bot, onconfirm, lost = false, repair, account }: Props = $props();
  let triggers = $state.raw<readonly BotTrigger[]>([]);
  let problem = $state<string | null>(null);
  let read = $state(new Date(0));
  const home = $derived(homeOf(bot, triggers, { now: read, zone: bots.zone, nodes: bots.nodes, lost }));

  // What each trigger of the bot did, read now and every 30 seconds while the Home shows (THR-277, THR-280).
  $effect(() => {
    const id = bot.id;
    let live = true;
    const load = async (): Promise<void> => {
      const result = await bots.api.triggers(id);
      if (!live) return;
      if (result.ok) triggers = result.value;
      problem = result.ok ? null : result.error.message;
      read = new Date();
    };
    void load();
    const timer = setInterval(() => { if (panelPage.active && !document.hidden) void load(); }, POLL_MS);
    return () => {
      live = false;
      clearInterval(timer);
    };
  });
</script>

<!-- The Home of a bot (THR-277; mockup code-bots version 6, the first tab of the right panel). -->
<div class="home">
  <p class="state">{home.state}{#if home.next !== null}<span class="next">{home.next}</span>{/if}</p>
  {#if problem !== null}<p class="problem" role="status">The triggers are not read: {problem}</p>{/if}
  <HomeGroup title="Needs you" lines={home.needsYou} asks>
    {#snippet end(line)}{#if line.id === 'terms' && onconfirm}<FormButton size="sm" onclick={onconfirm}>Confirm</FormButton>{/if}{/snippet}
  </HomeGroup>
  {@render repair?.()}
  <HomeGroup title="In progress" lines={home.inProgress} />
  <HomeGroup title="Waiting" lines={home.waiting} />
  <Strangers {bots} {bot} strangers={home.notOnList} />
  <HomeGroup title="Planned" lines={home.planned} folded />
  <HomeGroup title="Closed" lines={home.closed} folded />
  {@render account?.()}
  <section class="starts" aria-label="Starts on">
    <h3>Starts on</h3>
    {#each home.startsOn as words (words)}<p class="trigger">{words}</p>{:else}<p class="trigger">No trigger</p>{/each}
  </section>
</div>

<style>
  .home {
    display: flex;
    flex-direction: column;
    padding-block-end: var(--space-2);
  }

  .state {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: var(--space-4) var(--space-4) 0;
    font-size: var(--text-sm);
  }

  .next {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .problem {
    margin: 0;
    padding: var(--space-2) var(--space-4) 0;
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }

  h3 {
    margin: 0;
    padding: var(--space-4) var(--space-4) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .trigger {
    margin: 0;
    padding: var(--space-1) var(--space-4);
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
