<script lang="ts">
  import { untrack } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import { withSent } from '$lib/agent-threads/live/timeline';
  import Card from '../composer/Card.svelte';
  import Timeline from '../timeline/Timeline.svelte';
  import type { Project } from '../inbox/inbox';
  import { MODELS_WAITING, type DraftModels } from './choice';
  import { noticeParts } from './notice';
  import { draftProjects, headingOf } from './project';
  import WorkspaceRepositories from './WorkspaceRepositories.svelte';
  import ProjectPicker from './ProjectPicker.svelte';
  import ProjectForm from '../add-project/ProjectForm.svelte';
  import type { LocalProject } from '$lib/agent-threads/projects/projects';
  import AddProject from '../add-project/AddProject.svelte';
  import { startFolder, type ProjectFormSource } from '../add-project/sources';
  import { folderListOf } from '../add-project/walk.svelte';
  import type { ThreadDraft } from './thread-draft.svelte';
  import type { CommandSearch } from '../composer/mentions/sources';

  interface Props {
    draft: ThreadDraft;
    live: LiveThreads;
    /** The projects of this computer: the folders of its threads. */
    projects: readonly Project[];
    /** The thread started by the first send: its id. */
    onStarted: (thread: string) => void;
    onCancelHandoff?: () => void;
    /** Open the project picker from the start, for the gallery. */
    picking?: boolean;
    active?: boolean;
  }

  const { draft, live, projects, onStarted, onCancelHandoff, picking = false, active = true }: Props = $props();
  let models = $state<DraftModels>(MODELS_WAITING);
  /** A folder the person added from the picker, listed until a thread of it is. */
  let added = $state<string | null>(null);
  let projectForm = $state<ProjectFormSource | null>(null);
  let registered = $state<readonly LocalProject[]>([]);
  let multiRepo = $state(false);
  let projectProblem = $state<string | null>(null);
  let projectAsk = 0;
  const saved = $derived([...projects, ...registered.filter((project) => !projects.some((known) => known.folder === project.folder)).map((project) => ({ ...project, count: 0 }))]);
  const known = $derived(draftProjects(saved, added));
  const heading = $derived(headingOf(draft.folder, known, draft.scratch));
  const commandFolder = $derived(active && draft.handoff === undefined && !draft.scratch && draft.choice.program === 'claude_code' ? draft.folder : null);
  const onCommands = $derived.by((): CommandSearch | undefined => {
    const runner = live;
    const folder = commandFolder;
    if (!runner.linked || folder === null) return undefined;
    return async () => {
      if (runner !== live || !runner.linked || commandFolder !== folder) return null;
      const answer = await runner.call({ call: 'commands', program: 'claude_code', folder });
      if (runner !== live || !runner.linked || commandFolder !== folder) return null;
      return answer.ok && answer.outcome.outcome === 'commands' ? answer.outcome : null;
    };
  });
  function selectProviderCommand(name: string): boolean {
    const folder = commandFolder;
    if (folder === null || !live.linked) return false;
    draft.selectClaudeCommand(folder, name);
    return true;
  }

  const commands = $derived(onCommands === undefined ? undefined : { onCommands, onProviderCommand: selectProviderCommand });
  const engine = $derived(draft.engine((action) => live.call(action, { retryOnLimit: draft.handoff === undefined }), onStarted, models, { retry: loadModels, commands }));
  const repositories = $derived(registered.filter((project) => project.folder !== draft.folder));
  const notice = $derived(draft.notice !== null && draft.notice.folder === draft.folder && draft.notice.lines.length > 0 ? draft.notice.lines : null);

  let asks = 0;

  /**
   * Asks the runner for the models of each program (TH104): when the page opens, each time the picker opens, and from
   * Retry. A list stays shown while it asks again and when a later ask fails; until one comes, the picker says why it has only the default and how
   * long it has waited. An older answer does not replace a list that a newer one gave.
   */
  function loadModels(): void {
    const runner = live;
    if (!active || runner.linked !== true) return;
    const connection = runner.connectionGeneration;
    const ask = ++asks;
    if (models.state !== 'listed') models = { state: 'waiting', since: models.state === 'waiting' ? (models.since ?? Date.now()) : Date.now() };
    void runner.call({ call: 'models' }).then((answer) => {
      if (!active || ask !== asks || live !== runner || runner.linked !== true || runner.connectionGeneration !== connection) return;
      if (answer.ok && answer.outcome.outcome === 'models') {
        const { models: lists, statuses } = answer.outcome;
        models = { state: 'listed', lists, statuses };
      } else if (models.state !== 'listed') {
        models = { state: 'failed', words: answer.ok ? 'the runner gave no list' : answer.words };
      }
    });
  }

  $effect(() => {
    if (!active) return;
    void live.connectionGeneration;
    if (live.linked === true) untrack(loadModels);
    else if (live.linked === false && untrack(() => models.state) !== 'listed') {
      models = { state: 'failed', words: untrack(() => live.problem) ?? 'the Code runner is disconnected' };
    }
  });

  $effect(() => {
    if (draft.handoff === undefined) untrack(loadProjects);
  });

  $effect(() => {
    if (!active || draft.handoff !== undefined || live.linked !== true || draft.folder === null || repositories.length === 0) return;
    let current = true;
    void live.call({ call: 'version' }).then((answer) => {
      if (current) multiRepo = answer.ok && answer.outcome.outcome === 'version' && answer.outcome.workspaceStart === true;
    });
    return () => { current = false; };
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
    projectForm = null;
    choose(folder);
  }

  function choose(folder: string): void {
    if (!projects.some((project) => project.folder === folder)) added = folder;
    draft.inFolder(folder);
  }
</script>

<!--
  T3 Code's new thread (`ChatView.tsx` draft hero, `DraftHeroHeadline.tsx`): no form. The heading names the project over
  the composer, which stands in the middle of the canvas; the composer's pickers set the program, the model, the effort
  and the access, and the first send starts the thread.
-->
<div class="draft">
  <div class="stack">
    {#if draft.sent !== null}
      <!-- The send is starting the thread: the prompt shows at once, with the program at work (T3 opens the thread on send). -->
      <div class="sent"><Timeline entries={withSent([], { thread: '', ...draft.sent })} working onDecide={() => undefined} /></div>
    {:else if draft.handoff !== undefined}
      <div class="hero">
        <h1>Handoff to Claude Code</h1>
        <p>From {draft.handoff.selection.title} · Claude Code Plan</p>
        <p>Worktree <code>{draft.handoff.selection.worktree}</code></p>
        {#if draft.handoffUncertain}<p role="status">Check the thread list for the receiving thread before opening another handoff.</p>{/if}
        <button type="button" class="quiet" onclick={onCancelHandoff}>Return to source thread</button>
      </div>
    {:else}
    <div class="hero">
      <h1>
        {#if heading.kind === 'build'}
          <span>What should we build in</span>
          <!-- The mark follows the name with no space, as T3's suffix does. -->
          <span class="project"><ProjectPicker projects={known} folder={draft.folder} words={heading.name} onChoose={choose} onAdd={() => draft.addProject()} open={picking} /><span>?</span></span>
        {:else if heading.kind === 'scratch'}
          <span>What should we work on?</span>
        {:else if heading.kind === 'choose'}
          <span><ProjectPicker projects={known} folder={null} words="Choose a project" onChoose={choose} onAdd={() => draft.addProject()} open={picking} /> to start</span>
        {:else}
          <span><ProjectPicker projects={known} folder={null} words="Add a project" onChoose={choose} onAdd={() => draft.addProject()} open={picking} /> to start</span>
        {/if}
      </h1>
      <!-- T3: under a scratch draft its project picker says "No project"; under any other, the way to one. -->
      <p class="sub">
        {#if heading.kind === 'scratch'}
          <ProjectPicker projects={known} folder={null} words="No project" onChoose={choose} onAdd={() => draft.addProject()} open={picking} />
        {:else}
          <button type="button" class="quiet" onclick={() => draft.withoutProject()}>or start without a project</button>
        {/if}
      </p>
      {#if multiRepo && draft.folder !== null && repositories.length > 0}
        <WorkspaceRepositories projects={repositories} {draft} />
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
    {#key draft}
      <Card {engine} {active} title={draft.handoff === undefined ? 'New thread' : 'Provider handoff draft'}
        {...(draft.handoff === undefined ? {} : { start: draft.handoff.selection.text })} />
    {/key}
  </div>
</div>

{#if active}<AddProject bind:open={draft.adding} list={(folder) => live.call({ call: 'folders', folder }).then(folderListOf)} start={startFolder(known)} onAdd={choose} onForm={(source) => { projectForm = source; }} />{/if}
{#if active && projectForm !== null}<ProjectForm source={projectForm} start={startFolder(known)} call={(action) => live.call(action)} onClose={() => { projectForm = null; }} onCreated={created} />{/if}

<style>
  /* The composer in the middle of the canvas, low when the window is short (T3: items-center, items-end under 34rem). */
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

  @media (height < 34rem) {
    .draft {
      align-items: flex-end;
    }
  }

  .sent {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
  }

  .stack {
    display: grid;
    gap: var(--space-4);
    inline-size: 100%;
    max-inline-size: var(--code-lane);
    margin-inline: auto;
  }

  /* T3: 24 px, 30 px from 640 px, weight 400, tight tracking, centred; the project's name is weight 500. */
  h1 {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: center;
    margin: 0;
    color: var(--text);
    font-size: var(--text-2xl);
    font-weight: var(--weight-regular);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-tight);
    text-align: center;
  }

  /* T3's 30 px from 640 px: the large heading's step up. */
  @media (width >= 40rem) {
    h1 {
      font-size: calc(var(--text-2xl) * 1.25);
    }
  }

  .sub {
    display: flex;
    justify-content: center;
    min-block-size: var(--space-6);
    margin: var(--space-2) 0 0;
    font-size: var(--code-text-small);
  }

  /* T3's InlineButton tone "muted": quiet words that brighten on hover. */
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

  .project {
    display: inline-flex;
    min-inline-size: 0;
    max-inline-size: 100%;
    font-weight: var(--weight-medium);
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
