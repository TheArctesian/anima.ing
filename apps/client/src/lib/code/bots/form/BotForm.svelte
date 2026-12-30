<script lang="ts">
  import { untrack } from 'svelte';
  import type { Bot } from '../api';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { isMac } from '$lib/platform/mac';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import Kbd from '../../kit/Kbd.svelte';
  import ChipPicker from '../../pickers/ChipPicker.svelte';
  import PlacePicker from '../../pickers/PlacePicker.svelte';
  import ProgramPicker from '../../pickers/ProgramPicker.svelte';
  import RepositoryPicker from '../../pickers/RepositoryPicker.svelte';
  import type { BotsState } from '../bots.svelte';
  import { readChosen } from '../import/files';
  import { IMPORT_SOURCES } from '../import/sources';
  import { TERMS_COPY, WORKER_CAUTION_COPY } from '../words';
  import { seeded } from '../draft/draft';
  import { BotChoicesRead } from './choices.svelte';
  import { draftOf, emptyDraft, formPlaces, inputOf, pinned, withImported, type BotDraft, type DraftField } from './form';
  import RemoteModel from '../../mobile/launch/RemoteModel.svelte';
  import RunsWhen from './RunsWhen.svelte';
  import { usePage } from '$lib/page/workspace/context';

  const panelPage = usePage();

  interface Props {
    bots: BotsState;
    solid?: boolean;
  }

  const { bots, solid = false }: Props = $props();
  const id = $props.id();
  let editing = $state.raw<Bot | undefined>();
  // svelte-ignore state_referenced_locally
  const read = new BotChoicesRead(bots.api);
  const mac = isMac(globalThis.navigator?.userAgent ?? '');
  let draft = $state<BotDraft>(emptyDraft('UTC'));
  let errors = $state<Partial<Record<DraftField, string>>>({});
  let refusal = $state<string | null>(null);
  let busy = $state(false);
  let template = $state<HTMLInputElement>();

  // Each opening starts from the bot that it changes, or from an empty form, and reads the choices again.
  $effect(() => {
    if (bots.editing === null) return;
    // Keep the draft and original revision together across polling updates.
    const key = bots.editing;
    const bot = untrack(() => bots.list.find((each) => each.id === key));
    const seed = untrack(() => (key === 'new' ? bots.takeSeed() : null));
    editing = bot;
    draft = bot !== undefined ? draftOf(bot, bots.zone) : seed === null ? emptyDraft(bots.zone) : seeded(emptyDraft(bots.zone), seed, bots.zone);
    errors = {};
    refusal = null;
    void read.load();
  });

  const fullName = $derived(read.fullName(draft.projectId, draft.repositoryId));
  const places = $derived(formPlaces(read.choices, read.hubReady, draft.program, fullName));
  const initial = $derived(draft.name.slice(0, 1).toUpperCase());
  const chipError = $derived(errors.repository ?? errors.place);

  function close(): void {
    bots.editing = null;
  }

  async function save(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (busy || (bots.editing !== 'new' && editing === undefined)) return;
    const checked = inputOf(draft);
    if (!checked.ok) {
      errors = checked.errors;
      return;
    }
    errors = {};
    busy = true;
    const result = editing === undefined ? await bots.api.make(checked.input) : await bots.api.change(editing.id, editing.revision, checked.input);
    busy = false;
    refusal = bots.settle(result);
    if (!result.ok) return;
    bots.open(result.value.id);
    close();
  }

  /** Ctrl+Enter, or Command+Enter on a Mac, makes or saves the bot from any field. */
  function onkeydown(event: KeyboardEvent): void {
    if (bots.editing === null || event.key !== 'Enter' || !(mac ? event.metaKey : event.ctrlKey) || busy) return;
    event.preventDefault();
    void save();
  }

  /** "Template": an Anima bot file fills what it does, the program and the triggers; the hub reads it (THR-292). */
  async function loadTemplate(list: FileList | null): Promise<void> {
    const info = IMPORT_SOURCES.find((each) => each.source === 'ANIMA');
    if (list === null || list.length === 0 || info === undefined) return;
    const files = await readChosen(list, info);
    if (template !== undefined) template.value = '';
    if (!files.ok) {
      refusal = files.words;
      return;
    }
    const preview = await bots.api.importPreview({ source: 'ANIMA', files: [...files.files] });
    const first = preview.ok ? preview.value.drafts[0] : undefined;
    if (first === undefined) {
      refusal = preview.ok ? 'The file holds no bot.' : preview.error.message;
      return;
    }
    draft = withImported(draft, first, bots.zone);
    refusal = null;
  }
</script>

<svelte:window onkeydown={panelPage.active ? onkeydown : undefined} />

{#snippet fromTemplate()}
      <input type="file" accept=".json,application/json" hidden tabindex="-1" bind:this={template} onchange={(event) => void loadTemplate(event.currentTarget.files)} />
      <FormButton tone="ghost" size="sm" onclick={() => template?.click()}><CodeIcon name="file-text" />Template</FormButton>
{/snippet}

{#snippet workerCount()}
      <ChipPicker label="More" value="Workers {draft.workers}" plain popup="dialog" width={4.5}>
        {#snippet panel()}
          <label class="workers">
            <span>Workers</span>
            <input type="number" min="0" data-autofocus bind:value={draft.workers} aria-invalid={errors.workers !== undefined || undefined} />
          </label>
          <p class="quiet">The most worker sessions of one run. 0: the run works alone.</p>
          {#if draft.workers >= (editing?.workerCaution ?? 16)}<p class="caution" role="status">{WORKER_CAUTION_COPY}</p>{/if}
        {/snippet}
      </ChipPicker>
{/snippet}

<!-- The sheet of a bot (THR-293; mockup code-bots version 8): the name, what it does, three choices and when it runs; the workers under "More". -->
<Modal {solid} headerActions={solid ? fromTemplate : undefined} open={bots.editing !== null} title={editing === undefined ? 'New bot' : `Change ${editing.name}`} onClose={close} preset="md" lowered>
  <form id="{id}-bot" class="sheet" class:phone-bot-editor={solid} onsubmit={save} novalidate>
    <div class="identity">
      <span class="mark" aria-hidden="true">{#if initial === ''}<CodeIcon name="bot" />{:else}{initial}{/if}</span>
      <div class="naming">
        <input class="name" aria-label="Name" placeholder={solid ? 'Bot name' : 'name'} autocomplete="off" spellcheck="false" maxlength="32" bind:value={draft.name} aria-invalid={errors.name !== undefined || undefined} aria-describedby="{id}-handle" />
        <p class="handle" id="{id}-handle">{#if errors.name !== undefined}<span class="error">{errors.name}</span>{:else}@anima-{draft.name === '' ? 'name' : draft.name} on GitHub{/if}</p>
      </div>
    </div>
    {#if solid}<label class="section-label" for="{id}-instructions">Instructions</label>{/if}
    <textarea id="{id}-instructions" class="what" aria-label="What it does" rows="4" placeholder={solid ? 'What should this bot do?' : 'What it does at each run. It reads this together with whatever started the run.'} bind:value={draft.instructions} aria-invalid={errors.instructions !== undefined || undefined}></textarea>
    {#if errors.instructions !== undefined}<p class="error" role="alert">{errors.instructions}</p>{/if}
    {#if solid}<div class="run-config"><span>Run settings</span>{@render workerCount()}</div>{/if}
    <div class="chips" role="group" aria-label="Program, place and repository">
      <ProgramPicker value={draft.program} onChoose={(program) => ((draft.program = program), (draft.folder = ''))} />
      <PlacePicker entries={places.entries} value={draft.place} folder={draft.folder} folders={places.folders} noFolder={fullName === undefined ? 'Choose the repository first: a node offers the folders of one repository.' : undefined} invalid={errors.place !== undefined} problem={read.problem} onChoose={(place, folder) => ((draft.place = place), (draft.folder = folder))} />
      <RepositoryPicker projects={read.projects} projectId={draft.projectId} repositoryId={draft.repositoryId} invalid={errors.repository !== undefined} onChoose={(choice) => ((draft.projectId = choice.projectId), (draft.repositoryId = choice.repositoryId), (draft.folder = ''))} />
    </div>
    {#if chipError !== undefined}<p class="error" role="alert">{chipError}</p>{/if}
    {#if pinned(draft.place)}
      {#key draft.place}
        <RemoteModel device={draft.place} model={draft.localModel} disabled={busy} supervised choose={(model) => { draft.localModel = model; }} />
      {/key}
    {:else if draft.localModel}
      <button type="button" onclick={() => { draft.localModel = ''; }}>Clear {draft.localModel} and use provider default</button>
    {/if}
    {#if errors.localModel}<p class="error" role="alert">{errors.localModel}</p>{/if}
    <RunsWhen phone={solid} bind:draft error={errors.schedule} />
    <p class="quiet">{TERMS_COPY[draft.program]}</p>
    {#if editing !== undefined}<p class="quiet">A change clears the confirmation: the bot starts again after you confirm it.</p>{/if}
    {#if refusal !== null}<p class="error" role="alert">{refusal}</p>{/if}
  </form>
  {#snippet footer()}
    <div class="foot">
      {#if !solid}{@render fromTemplate()}{@render workerCount()}{/if}
      <!-- Cancel and Create stay together at the end; on a narrow sheet they go to a line of their own. -->
      <span class="end">
        <FormButton tone="secondary" onclick={close}>Cancel</FormButton>
        <FormButton tone="primary" type="submit" form="{id}-bot" disabled={busy}>{editing === undefined ? 'Create' : 'Save'}<span class="keys"><Kbd keys={mac ? '⌘↵' : 'Ctrl ↵'} /></span></FormButton>
      </span>
    </div>
  {/snippet}
</Modal>

<style>
  .sheet {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .identity {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  /* The bot's mark: its first letter on the accent, as a new contact's (mockup code-bots version 8). */
  .mark {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: calc(var(--space-10) + var(--space-1));
    block-size: calc(var(--space-10) + var(--space-1));
    border-radius: var(--radius-lg);
    background: linear-gradient(135deg, var(--accent-pressed), var(--accent));
    color: var(--surface-base);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .naming {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
  }

  .name {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-tight);
  }

  .name::placeholder {
    color: var(--text-tertiary);
  }

  .name:focus-visible {
    border-radius: var(--radius-sm);
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .handle {
    margin: 0;
    color: var(--code-quiet-text);
    font-family: var(--font-mono);
    font-size: var(--code-text-meta);
  }

  .what {
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: calc(var(--space-16) * 1.5);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    line-height: var(--leading-normal);
    resize: vertical;
  }

  .what::placeholder {
    color: var(--text-tertiary);
  }

  .what:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-thin) * -1);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .quiet,
  .error,
  .caution {
    margin: 0;
    font-size: var(--code-text-meta);
    line-height: var(--leading-normal);
  }

  .quiet {
    color: var(--code-quiet-text);
  }

  .error {
    color: var(--status-down-text);
  }

  .caution {
    color: var(--status-warning-text);
  }

  .foot {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }

  .end {
    display: flex;
    gap: var(--space-2);
    margin-inline-start: auto;
  }

  .keys {
    display: contents;
  }

  /* A touch screen has no keys to show. */
  @media (pointer: coarse) {
    .keys {
      display: none;
    }
  }

  .workers {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    justify-content: space-between;
    padding: var(--space-2);
  }

  .workers input {
    inline-size: calc(var(--space-16) * 1.1);
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
  }

  .workers + .quiet,
  .workers ~ .caution {
    padding: 0 var(--space-2) var(--space-2);
  }
</style>
