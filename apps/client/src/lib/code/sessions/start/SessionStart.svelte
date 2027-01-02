<script lang="ts">
  import Card from '../../composer/Card.svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { FIRST_CHOICE, type DraftChoice } from '../../draft/choice';
  import { osOfPlatform } from '../../node-choice/nodes';
  import PlacePicker from '../../pickers/PlacePicker.svelte';
  import { isNode, placeEntries, placeWords, THIS_COMPUTER } from '../../pickers/places';
  import RepositoryPicker from '../../pickers/RepositoryPicker.svelte';
  import { shortName } from '../../pickers/repositories';
  import { useHub } from '$lib/hub/context';
  import { usePage } from '$lib/page/workspace/context';
  import AccountChip from '../../accounts/AccountChip.svelte';
  import AccountNote from '../../accounts/AccountNote.svelte';
  import { accountField, CHOOSE_ACCOUNT, hasChoice, type Wanted } from '../../accounts/choice';
  import { AccountMenu } from '../../accounts/menu.svelte';
  import type { StartChoices } from '../api';
  import type { SessionsState } from '../sessions.svelte';
  import { startEngine } from './engine';
  import { ANY, HUB_LOAD_COPY, HUB_LOAD_LINE, hubPlaced, offeredProject, startedWords, startInput, startOffers, type StartDraft } from './start';

  interface Props {
    sessions: SessionsState;
    /** Starts the thread on this computer instead, in the draft of its runner; none where this computer runs no threads. */
    onHere?: (() => void) | undefined;
  }

  const { sessions, onHere }: Props = $props();
  let choices = $state.raw<StartChoices>({ targets: [], hubProjects: [], projects: [], devices: [] });
  let choice = $state<DraftChoice>(FIRST_CHOICE);
  let start = $state<Omit<StartDraft, 'prompt' | 'program'>>({ device: ANY, project: '', folder: '', hubLoad: false });
  let wanted = $state<Wanted>(null);
  let repository = $state({ projectId: '', repositoryId: '' });
  let problem = $state<string | null>(null);
  let done = $state<string | null>(null);
  /** The whole text of the warning shows under its line; a touch screen has no title to show it. */
  let whole = $state(false);
  /** One launch ID for one start, kept for each retry of the same start (K10 Section 6.5 B); any change makes a new one. */
  let attempt: { readonly key: string; readonly launch: string } | null = null;
  const program = $derived(choice.program === 'codex' ? 'codex' : 'claude_code');
  const names = $derived(new Map(choices.devices.map((device) => [device.id, device.name])));
  const here = $derived(onHere === undefined ? null : { name: '', os: osOfPlatform(globalThis.navigator?.platform ?? '') });
  const offered = $derived(new Set(choices.targets.filter((target) => target.program === program).map((target) => target.device)));
  const entries = $derived(placeEntries(choices.devices, { here, hubReady: null, offered }));
  const placed = $derived(hubPlaced(start.device));
  const menu = new AccountMenu(useHub());
  const page = usePage();
  const held = $derived(menu.of(program));

  // The page stays mounted while the person is in Settings, so each return reads the accounts again.
  $effect(() => {
    if (page.active) void menu.load();
  });

  // Each opening reads the folders that the nodes offer now (TH33), the repositories of the hub (TH210) and the devices.
  $effect(() => {
    void sessions.api.choices().then((result) => {
      if (result.ok) choices = result.value;
      else problem = result.error.message;
    });
  });

  function place(id: string, folder: string): void {
    if (id === THIS_COMPUTER) {
      onHere?.();
      return;
    }
    const node = isNode(id);
    start = { ...start, device: id, folder, project: node ? offeredProject(choices.targets, id, program, folder) : isNode(start.device) ? '' : start.project };
    if (node) repository = { projectId: '', repositoryId: '' };
    done = null;
  }

  async function send(prompt: string): Promise<{ ok: true } | { ok: false; words: string }> {
    const given = placed ? accountField(held, wanted) : {};
    if (given === null) return { ok: false, words: CHOOSE_ACCOUNT };
    const key = JSON.stringify([start, program, given, prompt]);
    if (attempt?.key !== key) attempt = { key, launch: crypto.randomUUID() };
    const read = startInput({ ...start, ...given, program, prompt }, attempt.launch);
    if (!read.ok) return { ok: false, words: read.words };
    const result = await sessions.api.start(read.input);
    if (!result.ok) return { ok: false, words: result.error.message };
    const said = startedWords(result.value.state, result.value.cause, start.device);
    if (!said.done) return { ok: false, words: said.words };
    attempt = null;
    done = said.words;
    return { ok: true };
  }

  function choose(next: DraftChoice): void {
    if (next.program !== choice.program) wanted = null;
    choice = next;
  }

  const engine = $derived(startEngine(choice, choose, send));
</script>

{#snippet chips()}
  <div class="chips">
  <PlacePicker {entries} value={start.device} folder={start.folder} folders={(device) => startOffers(choices.targets, device, program)} {problem} onChoose={place} />
  <RepositoryPicker projects={choices.projects} projectId={repository.projectId} repositoryId={repository.repositoryId} fixed={isNode(start.device) ? (start.project === '' ? 'Choose a folder' : shortName(start.project)) : null}
    onChoose={(chosen) => ((repository = chosen), (start = { ...start, project: `github.com/${chosen.fullName}` }), (done = null))} />
  {#if placed && hasChoice(held, wanted)}<AccountChip {menu} {program} {held} {wanted} nodes={names} onpick={(next) => { wanted = next; done = null; }} />{/if}
  </div>
{/snippet}

<!--
  The start of a session (THR-289, THR-291, THR-293; mockup code-bots version 8): no dialog. The new-thread composer,
  with "Runs on" and the repository beside the paperclip; on the hub or any device the hub makes a worktree.
-->
<div class="draft">
  <div class="stack">
    <div class="hero">
      <h1>What should we build on <span class="place">{placeWords(start.device, names)}</span>?</h1>
      <p class="sub">{placed ? 'The hub makes a worktree of the repository for the session.' : 'The session runs in the folder that the node offers.'}</p>
      <div class="note"><AccountNote {menu} {program} {held} {wanted} nodes={names} anyDevice={start.device === ANY} computer={placed ? undefined : names.get(start.device)} /></div>
    </div>
    {#if placed}
      <!--
        The load of the hub (THR-290) as one quiet line: the mark, the short words, the confirmation. The short words are a
        button that shows the whole text under the line, as a title cannot on a touch screen.
      -->
      <div class="load">
        <p class="line" title={HUB_LOAD_COPY}>
          <CodeIcon name="triangle-alert" />
          <button type="button" class="why" aria-expanded={whole} aria-controls="hub-load-copy" onclick={() => (whole = !whole)}>{HUB_LOAD_LINE}</button>
          <label class="confirm">
            <input type="checkbox" checked={start.hubLoad} aria-describedby="hub-load-copy" onchange={(event) => (start = { ...start, hubLoad: event.currentTarget.checked })} />
            I understand
          </label>
        </p>
        <p id="hub-load-copy" class="copy" class:whole>{HUB_LOAD_COPY}</p>
      </div>
    {/if}
    {#if done !== null}<p class="done" role="status">{done}</p>{/if}
    {#key sessions}<Card {engine} title="New session" {chips} />{/key}
  </div>
</div>

<style>
  /* Beside the paperclip of the card, before the model and the send. It takes the free room of its line first, so on a
     phone it stays beside the paperclip and the model and the send go to the next line. */
  .chips {
    display: flex;
    flex: 100 1 calc(var(--space-16) * 3);
    flex-wrap: wrap;
    gap: var(--space-1);
    align-items: center;
    min-inline-size: 0;
    margin-inline-start: var(--space-1);
  }

  .draft {
    display: flex;
    flex: 1;
    align-items: center;
    min-block-size: 0;
    padding: var(--space-3);
    overflow-y: auto;
  }

  @media (width >= 40rem) {
    .draft {
      padding-inline: var(--space-12);
    }
  }

  .stack {
    display: grid;
    /* The column is the width of the page, never the width of its longest line. */
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    inline-size: 100%;
    max-inline-size: var(--code-lane);
    margin-inline: auto;
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-2xl);
    font-weight: var(--weight-regular);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-tight);
    text-align: center;
  }

  @media (width >= 40rem) {
    h1 {
      font-size: calc(var(--text-2xl) * 1.25);
    }
  }

  .place {
    border-block-end: var(--border-thin) dotted var(--code-quiet-text);
    font-weight: var(--weight-medium);
  }

  .sub {
    display: flex;
    justify-content: center;
    margin: var(--space-2) 0 0;
    color: var(--text-quiet);
    font-size: var(--code-text-small);
  }

  .note {
    display: grid;
    justify-items: center;
  }

  .load {
    display: grid;
    gap: var(--space-1);
    justify-items: center;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-2);
    align-items: center;
    justify-content: center;
    min-inline-size: 0;
    margin: 0;
    white-space: nowrap;
  }

  .line :global(.code-icon) {
    flex: none;
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
    color: var(--status-degraded);
  }

  .why {
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    overflow: hidden;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-decoration: underline dotted;
    text-underline-offset: var(--space-1);
    text-overflow: ellipsis;
    cursor: pointer;
  }

  .why:focus-visible {
    border-radius: var(--radius-sm);
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .confirm {
    display: inline-flex;
    flex: none;
    gap: var(--space-1);
    align-items: center;
    color: var(--text);
    cursor: pointer;
  }

  .confirm input {
    margin: 0;
  }

  /* The whole copy for a screen reader only, until the short words are pressed. */
  .copy:not(.whole) {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .copy {
    max-inline-size: calc(var(--space-16) * 8);
    margin: 0;
    line-height: var(--leading-normal);
    text-align: center;
  }

  .load input {
    accent-color: var(--accent);
  }

  .done {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-small);
    text-align: center;
  }
</style>
