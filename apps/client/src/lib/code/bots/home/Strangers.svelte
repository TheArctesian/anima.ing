<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Bot } from '../api';
  import type { BotsState } from '../bots.svelte';
  import type { Stranger } from '../home';

  interface Props {
    bots: BotsState;
    bot: Bot;
    strangers: readonly Stranger[];
  }

  const { bots, bot, strangers }: Props = $props();
  let busy = $state<string | null>(null);
  let problem = $state<string | null>(null);

  /** Adds the account by its numeric ID (THR-268). Only the person, in the app, may change the list (R-771). */
  async function add(account: string): Promise<void> {
    busy = account;
    problem = await bots.change(() => bots.api.askers(bot.id, bot.revision, [...bot.askers.map((asker) => asker.account), account]));
    busy = null;
  }
</script>

<!-- "Not on the list" (THR-268): the accounts that asked and are not on "Who may ask", each with a button that adds it. -->
{#if strangers.length > 0}
  <section class="strangers" aria-label="Not on the list">
    <h3>Not on the list<span class="count">{strangers.length}</span></h3>
    <ul>
      {#each strangers as stranger (stranger.account)}
        <li>
          <span class="who">{stranger.login ?? 'An account'} <span class="id">#{stranger.account}</span></span>
          <FormButton size="sm" disabled={busy !== null} onclick={() => void add(stranger.account)}>Add to Who may ask</FormButton>
          <span class="times">Asked {stranger.times} {stranger.times === 1 ? 'time' : 'times'}</span>
        </li>
      {/each}
    </ul>
    {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
  </section>
{/if}

<style>
  h3 {
    display: flex;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-4) var(--space-4) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .count {
    font-weight: var(--weight-regular);
  }

  ul {
    margin: 0;
    padding: 0 var(--space-2);
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0 var(--space-2);
    padding: var(--space-2);
  }

  .who {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .id {
    color: var(--code-quiet-text);
    font-family: var(--font-mono);
    font-size: var(--code-text-meta);
  }

  .times {
    grid-column: 1 / 3;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .problem {
    margin: 0;
    padding: 0 var(--space-4);
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
