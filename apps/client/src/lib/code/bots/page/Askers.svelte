<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import type { Bot } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { addedAskers, removedAsker } from './askers';

  interface Props {
    bots: BotsState;
    bot: Bot;
  }

  const { bots, bot }: Props = $props();
  const id = $props.id();
  let typed = $state('');
  let problem = $state<string | null>(null);
  let busy = $state(false);
  const accounts = $derived(bot.askers.map((asker) => asker.account));

  async function send(next: readonly string[]): Promise<void> {
    busy = true;
    problem = await bots.change(() => bots.api.askers(bot.id, bot.revision, next));
    busy = false;
    if (problem === null) typed = '';
  }

  function add(event: SubmitEvent): void {
    event.preventDefault();
    const read = addedAskers(accounts, typed);
    if (!read.ok) {
      problem = read.words;
      return;
    }
    void send(read.accounts);
  }
</script>

<!--
  "Who may ask" (THR-268): only the person changes it, in this app or a browser (R-771); the hub refuses each other
  token. A login is the last one the hub saw: data from GitHub, never compared.
-->
<section class="askers" aria-labelledby="{id}-title">
  <h3 id="{id}-title">Who may ask</h3>
  <p class="about">A mention or a label of the bot starts a run only for these GitHub accounts. The hub compares the numeric ID of the account, never its login.</p>
  {#if bot.askers.length === 0}
    <p class="empty">No account may ask. The schedule and a failed run still start runs.</p>
  {:else}
    <ul>
      {#each bot.askers as asker (asker.account)}
        <li>
          <span class="who">{asker.login ?? 'An account'}</span>
          <span class="id">#{asker.account}</span>
          <FormButton size="sm" tone="ghost" disabled={busy} aria-label="Remove {asker.login ?? asker.account} from Who may ask" onclick={() => void send(removedAsker(accounts, asker.account))}>Remove</FormButton>
        </li>
      {/each}
    </ul>
  {/if}
  <form class="add" onsubmit={add}>
    <Input bind:value={typed} mono placeholder="Numeric account ID, for example 1234567" aria-label="GitHub account ID to add" invalid={problem !== null} />
    <FormButton size="md" type="submit" disabled={busy || typed.trim() === ''}>Add</FormButton>
  </form>
  {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
</section>

<style>
  .askers {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  h3 {
    margin: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  .about,
  .empty {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--text-sm);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    padding-block: var(--space-1);
  }

  .who {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .id {
    margin-inline-end: auto;
    color: var(--code-quiet-text);
    font-family: var(--font-mono);
    font-size: var(--code-text-meta);
  }

  .add {
    display: flex;
    gap: var(--space-2);
  }

  .add :global(input) {
    flex: 1;
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
