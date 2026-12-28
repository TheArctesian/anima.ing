<script lang="ts">
  import './destinations.css';
  import { programName } from '$lib/agent-threads/thread';
  import { localPicker } from '../mode/local.svelte';
  import { untrack } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { withSent } from '$lib/agent-threads/live/timeline';
  import Card from '../composer/Card.svelte';
  import Timeline from '../timeline/Timeline.svelte';
  import type { Project } from '../inbox/inbox';
  import { MODELS_WAITING, type DraftModels } from './choice';
  import { noticeParts } from './notice';
  import { draftProjects, headingOf } from './project';
  import ProjectPicker from './ProjectPicker.svelte';
  import NodeChooser from '../node-choice/NodeChooser.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ProjectForm from '../add-project/ProjectForm.svelte';
  import type { LocalProject } from '$lib/agent-threads/projects/projects';
  import AddProject from '../add-project/AddProject.svelte';
  import { startFolder } from '../add-project/sources';
  import { folderListOf } from '../add-project/walk.svelte';
  import { startsAfterTerms } from '../terms/context';
  import { accountWords, type ThreadDraft } from './thread-draft.svelte';
  import { flip, measure, type Places } from '$lib/motion/roles/flip';

  interface Props {
    draft: ThreadDraft;
    live: LiveThreads;
    /** The projects of this computer: the folders of its threads. */
    projects: readonly Project[];
    /** The thread started by the first send: its id. */
    onStarted: (thread: string) => void;
    /** Open the project picker from the start, for the gallery. */
    picking?: boolean;
  }

  const { draft, live, projects, onStarted, picking = false }: Props = $props();
  let models = $state<DraftModels>(MODELS_WAITING);
  /** A folder the person added from the picker, listed until a thread of it is. */
  let added = $state<string | null>(null);
  let registered = $state<readonly LocalProject[]>([]);
  let projectProblem = $state<string | null>(null);
  let projectAsk = 0;
  const saved = $derived([...projects, ...registered.filter((project) => !projects.some((known) => known.folder === project.folder)).map((project) => ({ ...project, count: 0 }))]);
  const known = $derived(draftProjects(saved, added));
  const heading = $derived(headingOf(draft.folder, known, draft.scratch));
  const local = localPicker();
  const confirmed = startsAfterTerms();
  const engine = $derived.by(() => {
    const base = draft.engine(confirmed((action) => live.call(action)), onStarted, models, () => {
      loadModels();
      void local?.refresh();
    });
    return local === undefined ? base : { ...base, catalogue: local.extend(base.catalogue) };
  });
  /** The send docks the page as the thread will be: the prompt at the top, the composer at the foot (T3 Code). */
  const docked = $derived(draft.sent !== null);
  let dock = $state<HTMLElement>();
  let before: Places | null = null;
  // Where the composer is before the page docks or comes back; then it moves from there to its new place (FLIP).
  $effect.pre(() => {
    void docked;
    before = untrack(() => (dock === undefined ? null : measure([dock])));
  });
  $effect(() => {
    void docked;
    const first = before;
    before = null;
    if (first !== null) untrack(() => flip(first));
  });
  const notice = $derived(draft.notice !== null && draft.notice.folder === draft.folder && draft.notice.lines.length > 0 ? draft.notice.lines : null);

  let asks = 0;

  /**
   * Asks the runner for the models of each program (TH104): when the page opens, each time the picker opens, and from
   * Retry. A list stays shown while it asks again and when a later ask fails; until one comes, the picker says why it has only the default and how
   * long it has waited. An older answer does not replace a list that a newer one gave.
   */
  function loadModels(): void {
    const ask = ++asks;
    if (models.state !== 'listed') models = { state: 'waiting', since: models.state === 'waiting' ? (models.since ?? Date.now()) : Date.now() };
    void live.call({ call: 'models' }).then((answer) => {
      if (answer.ok && answer.outcome.outcome === 'models') {
        const { models: lists, statuses } = answer.outcome;
        if (ask === asks || models.state !== 'listed') models = { state: 'listed', lists, statuses };
      } else if (ask === asks && models.state !== 'listed') {
        models = { state: 'failed', words: answer.ok ? 'the runner gave no list' : answer.words };
      }
    });
  }

  $effect(() => {
    untrack(loadModels);
  });

  // The account profiles (R-784): a draft whose runner cannot list them offers no choice, and its start uses the default.
  $effect(() => {
    const target = draft;
    if (local) target.localOrigin = local.origin;
    // Code can replace the draft without remounting this component.
    added = null;
    untrack(loadProjects);
    untrack(() => {
      void live.call({ call: 'profiles' }).then((answer) => {
        if (answer.ok && answer.outcome.outcome === 'profiles') target.profiles = answer.outcome.profiles;
      });
    });
  });

  async function loadProjects(): Promise<void> {
    const ask = ++projectAsk;
    const result = await live.call({ call: 'projects' });
    if (ask !== projectAsk) return;
    if (result.ok && result.outcome.outcome === 'projects') {
      registered = result.outcome.projects;
      projectProblem = null;
    } else projectProblem = result.ok ? 'Saved projects could not be loaded.' : result.words;
  }

  function created(folder: string, projects: readonly LocalProject[]): void {
    projectAsk += 1;
    registered = projects;
    projectProblem = null;
    draft.projectForm = null;
    choose(folder);
  }

  function choose(folder: string): void {
    if (!projects.some((project) => project.folder === folder)) added = folder;
    draft.inFolder(folder);
  }
</script>

<div class="draft" class:docked>
  <div class="stack">
    {#if draft.sent !== null}
      <!-- The send is starting the thread: the prompt shows at once, with the program at work (T3 opens the thread on send). -->
      <div class="sent"><Timeline entries={withSent([], { thread: '', ...draft.sent })} working onDecide={() => undefined} /></div>
    {:else}
    <div class="hero">
      {#if draft.handoff !== undefined}
        <h1>Continue in {programName(draft.choice.program)}</h1>
        {#if draft.handoffNotice}<p class="sub" role="status">{draft.handoffNotice}</p>{/if}
        <p class="sub">{#if draft.handoff}Review the messages and add your request before sending. Tools, reasoning and attachments stay behind.{:else if !draft.handoffNotice}No messages to copy. Enter your request below.{/if} The original thread stays separate.</p>
      {:else}
        <h1>What should we work on?</h1>
      {/if}
      <div class="draft-destinations" role="group" aria-label="Project and computer">
        <div class="project">
          <ProjectPicker projects={known} folder={draft.folder}
            words={heading.kind === 'build' ? heading.name : heading.kind === 'scratch' ? 'No project' : heading.kind === 'choose' ? 'Choose a project' : 'Add a project'}
            onChoose={choose} onAdd={() => draft.addProject()} open={picking} />
          {#if heading.kind !== 'scratch'}
            <button type="button" class="clear" title="Start without a project" aria-label="Start without a project" onclick={() => draft.withoutProject()}><CodeIcon name="x" /></button>
          {/if}
        </div>
        <NodeChooser />
        <button type="button" class="create" aria-label="New project" title="New project" onclick={() => draft.newProject()}><CodeIcon name="folder-plus" /><span>New project</span></button>
      </div>
      {#if draft.accounts.length > 0}
        <!-- A program with more than its usual folder: the person chooses the account of the thread (R-784). -->
        <p class="sub">
          <label class="account">
            <span>Account</span>
            <select value={draft.accountHandle} onchange={(event) => { draft.chooseAccount(event.currentTarget.value); }}>
              {#each draft.accounts as profile (profile.handle)}<option value={profile.handle}>{accountWords(profile)}</option>{/each}
            </select>
          </label>
        </p>
      {/if}
    </div>
    {/if}
    {#if projectProblem !== null}
      <p role="status">Saved projects are unavailable: {projectProblem} <button class="quiet" type="button" onclick={() => void loadProjects()}>Retry</button></p>
    {/if}
    {#if notice !== null}
      <div class="notice" role="note" aria-label="What this folder runs by itself">
        {#each noticeParts(notice) as part, index (index)}
          <p>{part.words}</p>
          {#if part.items.length > 0}<ul>{#each part.items as line, at (at)}<li>{line}</li>{/each}</ul>{/if}
        {/each}
      </div>
    {/if}
    <div class="dock" bind:this={dock}>{#key draft}<Card {engine} start={draft.handoff ?? ''} title="New thread" />{/key}</div>
  </div>
</div>

<AddProject bind:open={draft.adding} list={(folder) => live.call({ call: 'folders', folder }).then(folderListOf)} start={startFolder(known)} onAdd={choose} onForm={(source) => { draft.projectForm = source; }} />
{#if draft.projectForm !== null}<ProjectForm source={draft.projectForm} start={startFolder(known)} call={(action) => live.call(action)} onClose={() => { draft.projectForm = null; }} onCreated={created} />{/if}

<style>
  /* The composer in the middle of the canvas, low when the window is short (T3: items-center, items-end under 34rem). */
  .draft {
    display: flex;
    flex: 1;
    align-items: safe center;
    min-block-size: 0;
    padding: min(var(--space-3), 3vw);
    overflow-y: auto;
  }

  @media (width >= 40rem) {
    .draft {
      padding-inline: var(--space-12);
    }
  }

  @media (height < 34rem) {
    .draft {
      align-items: safe flex-end;
    }
  }

  .sent {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
  }

  /* Docked: the canvas of a thread, so the page that replaces it when the thread starts draws the same. */
  .draft.docked {
    flex-direction: column;
    align-items: stretch;
    padding: 0;
    overflow: hidden;
  }

  .docked .stack {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0;
    max-inline-size: none;
    min-block-size: 0;
  }

  .docked .sent {
    flex: 1;
  }

  /* The lane of ChatFoot: 6 px over the composer and 1rem under it, 8 px and 1.25rem from 640 px. */
  .docked .dock {
    padding: calc(var(--space-3) / 2) var(--space-3) calc(var(--space-4) + env(safe-area-inset-bottom));
  }

  @media (width >= 40rem) {
    .docked .dock {
      padding: var(--space-2) var(--space-12) calc(var(--space-5) + env(safe-area-inset-bottom));
    }
  }

  .docked .dock > :global(*) {
    max-inline-size: var(--code-lane);
    margin-inline: auto;
  }

  .stack {
    display: grid;
    gap: var(--space-4);
    inline-size: 100%;
    max-inline-size: var(--code-lane);
    margin-inline: auto;
    min-inline-size: 0;
    grid-template-columns: minmax(0, 1fr);
  }

  .draft:not(.docked) .stack {
    --code-composer-radius: var(--space-3);
  }

  h1 {
    margin: 0 0 var(--space-5);
    color: var(--text);
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-tight);
  }

  .sub {
    gap: var(--space-3);
    flex-wrap: wrap;
    display: flex;
    justify-content: flex-start;
    min-block-size: var(--space-6);
    margin: var(--space-2) 0 0;
    font-size: var(--code-text-small);
  }

  .quiet {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-quiet);
    font: inherit;
    cursor: pointer;
  }

  .quiet:hover {
    color: var(--text-secondary);
  }

  .quiet:focus-visible {
    border-radius: var(--radius-sm);
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .account {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    color: var(--text-quiet);
  }

  .account select {
    max-inline-size: 20rem;
    padding: 0 var(--space-1);
    border: var(--border-thin) solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  .notice {
    padding: var(--space-3);
    border: var(--border-thin) solid var(--status-degraded);
    border-radius: var(--radius-md);
    color: var(--text);
    font-size: var(--code-text-small);
    overflow-wrap: anywhere;
  }

  .notice p,
  .notice ul {
    margin: 0;
  }

  .notice p + p,
  .notice ul + p {
    margin-block-start: var(--space-2);
  }

  .notice ul {
    margin-block: var(--space-2) 0;
    padding-inline-start: var(--space-4);
  }
</style>
