<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { saveBlob } from '$lib/sessions/files/save';
  import Menu from '../../kit/Menu.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import type { Bot } from '../api';
  import type { BotsState } from '../bots.svelte';
  import type { BotAccount } from '../../accounts/bot.svelte';
  import { wantedOf } from '../../accounts/choice';
  import HubPlace from '../runner/HubPlace.svelte';
  import { failureWords, LOST_COPY, pauseWords, placeName, reasonWords, STATE_WORDS, startsOn, WORKER_CAUTION_COPY } from '../words';
  import Askers from './Askers.svelte';
  import BotAccountCard from './BotAccountCard.svelte';
  import TermsDialog from './TermsDialog.svelte';

  interface Props {
    bots: BotsState;
    bot: Bot;
    account: BotAccount;
    /** The confirmation of the terms is open; the Home's line "Confirm the terms" opens it too. */
    confirming?: boolean;
  }

  let { bots, bot, account, confirming = $bindable(false) }: Props = $props();
  let stopping = $state(false);
  let deleting = $state(false);
  let typed = $state('');
  let problem = $state<string | null>(null);
  let busy = $state(false);
  const place = $derived(placeName(bot, bots.nodes));
  const reason = $derived(bot.reason === null ? null : reasonWords(bot.reason, place, bot.reasonUntil === null ? null : new Date(bot.reasonUntil), bots.zone));
  const paused = $derived(pauseWords(bot));
  const triggers = $derived(startsOn(bot));
  const running = $derived(bot.activeRun !== null);

  async function act(run: () => ReturnType<BotsState['api']['pause']>): Promise<void> {
    busy = true;
    problem = await bots.change(run);
    busy = false;
  }

  /** "Export": the bot as an Anima bot file (anima.bot/1), with no sign-in, askers, place or repository (THR-292). */
  async function exportFile(): Promise<void> {
    const result = await bots.api.exportFile(bot.id);
    if (!result.ok) {
      problem = result.error.message;
      return;
    }
    saveBlob(`${bot.name}.anima-bot.json`, new Blob([result.value], { type: 'application/json' }));
  }

  async function remove(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (typed !== bot.name || busy) return;
    busy = true;
    const result = await bots.api.remove(bot.id, typed);
    busy = false;
    if (result.ok) {
      deleting = false;
      bots.removed(bot.id);
      return;
    }
    problem = result.error.code === 'CONFLICT' ? 'A run of this bot is active. Stop it first, then delete the bot.' : result.error.message;
    deleting = false;
  }
</script>

{#snippet accountCard()}<BotAccountCard {account} program={bot.program} nodes={bots.nodes} />{/snippet}

<!-- The page of a bot (THR-261 to THR-273): what it is, where it runs, who may ask it, and what the person can do with it. -->
<article class="bot" aria-label={bot.name}>
  <header>
    <span class="mark"><CodeIcon name="bot" size="sm" /></span>
    <div class="title">
      <h2>{bot.name}</h2>
      <p class="meta"><span class="mono">{bot.handle}</span> · {programName(bot.program)}{#if bot.localModel} · {bot.localModel}{/if} · {STATE_WORDS[bot.state]}</p>
    </div>
    <div class="actions">
      <FormButton size="sm" tone="ghost" onclick={() => (bots.editing = bot.id)}>Change</FormButton>
      {#if bot.state === 'PAUSED'}
        <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => act(() => bots.api.resume(bot.id))}>Resume</FormButton>
      {:else}
        <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => act(() => bots.api.pause(bot.id))}>Pause</FormButton>
      {/if}
      {#if running}<FormButton size="sm" tone="ghost" onclick={() => (stopping = true)}>Stop the run</FormButton>{/if}
      <FormButton size="sm" tone="danger" onclick={() => ((typed = ''), (deleting = true))}>Delete</FormButton>
      <Menu label="More actions of {bot.name}" face={{ icon: 'ellipsis' }} entries={[{ kind: 'choice', id: 'export', label: 'Export the bot file', icon: 'download' }]} side={{ side: 'below', align: 'end' }} onChoose={() => void exportFile()} />
    </div>
  </header>

  {#if account.lost}
    <div class="banner" role="status">
      <CodeIcon name="triangle-alert" size="sm" />
      <p>{LOST_COPY}</p>
      {#if account.standIn !== undefined}
        {@const next = account.standIn}
        <FormButton size="sm" tone="primary" busy={account.busy} onclick={() => void account.change(wantedOf(next))}>Use {next.label}</FormButton>
      {/if}
    </div>
  {:else if bot.terms === null}
    <div class="banner" role="status">
      <CodeIcon name="triangle-alert" size="sm" />
      <p>The bot does not start until you confirm its terms. Each change of the bot asks again.</p>
      <FormButton size="sm" tone="primary" onclick={() => (confirming = true)}>Confirm the terms</FormButton>
    </div>
  {:else if reason !== null}
    <p class="banner" role="status"><CodeIcon name="triangle-alert" size="sm" />{reason}.</p>
  {/if}
  {#if paused !== null}
    <p class="banner" role="status"><CodeIcon name="triangle-alert" size="sm" />{paused}.{#if bot.pauseReason} Last reason: {failureWords(bot.pauseReason)}.{/if} It starts nothing until you resume it.</p>
  {/if}
  {#if bot.activeWorkers >= bot.workerCaution}
    <p class="caution" role="status">{bot.activeWorkers} workers are active. {WORKER_CAUTION_COPY}</p>
  {/if}
  {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}

  <section aria-labelledby="{bot.id}-place">
    <h3 id="{bot.id}-place">Runs on {place}</h3>
    {#if bot.place.deviceId === null}
      <HubPlace {bots} program={bot.program} account={account.held.length > 0 ? accountCard : undefined} />
    {:else}
      <p class="mono">{bot.place.folder}</p>
    {/if}
  </section>
  <section aria-labelledby="{bot.id}-starts">
    <h3 id="{bot.id}-starts">Starts on</h3>
    <ul>{#each triggers as line (line)}<li>{line}</li>{/each}</ul>
    {#if bot.skippedWhilePaused > 0}<p class="quiet">{bot.skippedWhilePaused} triggers came while the bot was paused. They did not start a run.</p>{/if}
  </section>
  <section aria-labelledby="{bot.id}-work">
    <h3 id="{bot.id}-work">Instructions</h3>
    <p class="instructions">{bot.instructions}</p>
    <p class="quiet">At most {bot.workers} workers in one run.</p>
  </section>
  <Askers {bots} {bot} />
</article>

<TermsDialog {bots} {bot} open={confirming} onClose={() => (confirming = false)} />
<ConfirmModal
  open={stopping}
  title="Stop the run of {bot.name}?"
  body="The run and each of its workers stop. The bot stays as it is and starts again at its next trigger."
  confirmLabel="Stop the run"
  onConfirm={async () => {
    const result = await bots.api.stop(bot.id);
    if (result.ok) {
      bots.replace(result.value);
      stopping = false;
    }
    return result;
  }}
  onCancel={() => (stopping = false)}
/>
<Modal open={deleting} title="Delete {bot.name}?" onClose={() => (deleting = false)} preset="sm" warning>
  <form id="{bot.id}-delete" onsubmit={remove}>
    <p>The bot and its list of triggers go. Its threads stay. Write the name of the bot to delete it.</p>
    <Field label="Name of the bot">
      {#snippet children(link)}<Input {...link} bind:value={typed} mono autocomplete="off" />{/snippet}
    </Field>
  </form>
  {#snippet footer()}
    <FormButton tone="secondary" onclick={() => (deleting = false)}>Cancel</FormButton>
    <FormButton tone="danger" type="submit" form="{bot.id}-delete" disabled={typed !== bot.name || busy}>Delete the bot</FormButton>
  {/snippet}
</Modal>

<style>
  .bot {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    padding: var(--space-5) var(--space-6);
    overflow-y: auto;
    font-size: var(--code-text-body);
  }

  header {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  .mark {
    display: inline-flex;
    color: var(--code-quiet-text);
  }

  .title {
    flex: 1;
    min-inline-size: 0;
  }

  h2,
  h3 {
    margin: 0;
    font-weight: var(--weight-medium);
  }

  h2 {
    font-size: var(--text-md);
  }

  h3 {
    margin-block-end: var(--space-2);
    font-size: var(--text-sm);
  }

  .meta,
  .quiet {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .mono {
    font-family: var(--font-mono);
  }

  .actions {
    display: flex;
    gap: var(--space-1);
  }

  .banner {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    margin: 0;
    padding: var(--code-card-pad-block) var(--code-row-pad-inline);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--status-warning-text);
  }

  .banner p {
    flex: 1;
    margin: 0;
  }

  .caution {
    margin: 0;
    color: var(--status-warning-text);
  }

  .problem {
    margin: 0;
    color: var(--status-down-text);
  }

  ul {
    margin: 0;
    padding-inline-start: var(--space-5);
  }

  .instructions {
    margin: 0 0 var(--space-2);
    white-space: pre-wrap;
    line-height: var(--leading-normal);
  }
</style>
