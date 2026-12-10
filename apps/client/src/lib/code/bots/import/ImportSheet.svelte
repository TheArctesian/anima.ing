<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { BotImportInput, BotImportSource } from '$lib/hub/generated/graphql';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import RepositoryPicker from '../../pickers/RepositoryPicker.svelte';
  import type { BotImportPreview } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { BotChoicesRead } from '../form/choices.svelte';
  import { readChosen } from './files';
  import ImportReview from './ImportReview.svelte';
  import { reviewRows, type ReviewRow } from './review';
  import { IMPORT_SOURCES, linkProblem, sourceOfLink, type ImportSourceInfo } from './sources';

  interface Props {
    bots: BotsState;
  }

  const { bots }: Props = $props();
  const id = $props.id();
  // svelte-ignore state_referenced_locally
  const read = new BotChoicesRead(bots.api);
  let step = $state<'sources' | 'link' | 'review'>('sources');
  let from = $state<'computer' | 'repository'>('computer');
  let repository = $state({ projectId: '', repositoryId: '' });
  let link = $state('');
  let linkSource = $state<BotImportSource | ''>('');
  let rows = $state<ReviewRow[]>([]);
  let source = $state<BotImportSource>('CLAUDE_CODE_AGENT');
  let skipped = $state.raw<BotImportPreview['skipped']>([]);
  let problem = $state<string | null>(null);
  let busy = $state<BotImportSource | 'link' | null>(null);
  /** The hidden file fields of the cards, which a card opens; elements, not state. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- elements that the cards open, never read by the markup
  const pickers = new Map<BotImportSource, HTMLInputElement>();

  // Each opening starts again, at the step that the menu of the "+" named.
  $effect(() => {
    const start = bots.importing;
    if (start === null) return;
    step = start === 'apps' ? 'sources' : 'link';
    linkSource = start === 'file' ? 'ANIMA' : '';
    rows = [];
    skipped = [];
    problem = null;
    link = '';
    from = 'computer';
    void read.load();
  });

  function close(): void {
    bots.importing = null;
  }

  async function preview(input: BotImportInput, key: BotImportSource | 'link'): Promise<void> {
    busy = key;
    problem = null;
    const result = await bots.api.importPreview(input);
    busy = null;
    if (!result.ok) {
      problem = result.error.message;
      return;
    }
    if (result.value.drafts.length === 0) {
      problem = result.value.skipped.length === 0 ? 'No bot was found there.' : `No bot was found there: ${result.value.skipped.map((skip) => skip.reason).join('; ')}`;
      return;
    }
    rows = reviewRows(result.value.drafts);
    source = input.source;
    skipped = result.value.skipped;
    step = 'review';
  }

  function choose(info: ImportSourceInfo): void {
    if (from === 'repository') {
      if (repository.repositoryId === '') problem = 'Choose the repository that the hub reads.';
      else void preview({ source: info.source, repositoryId: repository.repositoryId }, info.source);
      return;
    }
    pickers.get(info.source)?.click();
  }

  async function chosen(info: ImportSourceInfo, list: FileList | null): Promise<void> {
    if (list === null || list.length === 0) return;
    const files = await readChosen(list, info);
    const input = pickers.get(info.source);
    if (input !== undefined) input.value = '';
    if (!files.ok) problem = files.words;
    else await preview({ source: info.source, files: [...files.files] }, info.source);
  }

  function fromLink(event: SubmitEvent): void {
    event.preventDefault();
    const source = linkSource === '' ? sourceOfLink(link) : linkSource;
    problem = linkProblem(link) ?? (source === null ? 'Say which app wrote the bots of this link.' : null);
    if (problem === null && source !== null) void preview({ source, link: link.trim() }, 'link');
  }

  function remember(source: BotImportSource) {
    return (node: HTMLInputElement) => {
      pickers.set(source, node);
      return () => pickers.delete(source);
    };
  }
</script>

<!-- The import of bots (THR-292; mockup code-bots version 8): the sources, or a link; then the review of what was found. -->
<Modal open={bots.importing !== null} title={step === 'review' ? 'Review the bots' : 'Import bots'} onClose={close} size="form" preset="md" footer={step === 'review' ? undefined : stepFooter}>
  {#if step === 'review'}
    <ImportReview {bots} {read} bind:rows {source} {skipped} onBack={() => (step = 'sources')} onDone={close} />
  {:else}
    <p class="lead">Instructions, triggers and schedules come across. Sign-ins, keys and secrets never do.</p>
    {#if step === 'sources'}
      <div class="from" role="radiogroup" aria-label="Read from">
        <button type="button" role="radio" aria-checked={from === 'computer'} onclick={() => (from = 'computer')}>This computer</button>
        <button type="button" role="radio" aria-checked={from === 'repository'} onclick={() => (from = 'repository')}>A repository</button>
        {#if from === 'repository'}<RepositoryPicker projects={read.projects} projectId={repository.projectId} repositoryId={repository.repositoryId} onChoose={(choice) => (repository = choice)} />{/if}
      </div>
      <ul class="cards" aria-label="Apps">
        {#each IMPORT_SOURCES as info (info.source)}
          {@const off = from === 'repository' && !info.repository}
          <li>
            <button type="button" class="card" disabled={off || busy !== null} aria-busy={busy === info.source} onclick={() => choose(info)}>
              <span class="card-name">{info.name}</span>
              <span class="card-where">{off ? 'Only from this computer' : info.where}</span>
              <span class="card-go">{busy === info.source ? 'Reading…' : from === 'repository' ? 'Read the repository' : info.pick === 'folder' ? 'Choose a folder…' : 'Choose a file…'}</span>
            </button>
            {#if info.pick === 'folder'}
              <input type="file" multiple hidden tabindex="-1" {...{ webkitdirectory: true }} {@attach remember(info.source)} onchange={(event) => void chosen(info, event.currentTarget.files)} />
            {:else}
              <input type="file" accept=".json,application/json" multiple hidden tabindex="-1" {@attach remember(info.source)} onchange={(event) => void chosen(info, event.currentTarget.files)} />
            {/if}
          </li>
        {/each}
      </ul>
      <button type="button" class="other" onclick={() => (step = 'link')}><CodeIcon name="link" />Or give a link of a file or folder on GitHub</button>
    {:else}
      <form id="{id}-link" class="link" onsubmit={fromLink}>
        <label class="field"><span>Link</span><input type="url" placeholder="https://github.com/owner/repo/tree/main/.claude/agents" autocomplete="off" spellcheck="false" bind:value={link} /></label>
        <label class="field"><span>Written by</span>
          <select bind:value={linkSource}>
            <option value="">The app its folder names</option>
            {#each IMPORT_SOURCES as info (info.source)}<option value={info.source}>{info.name}</option>{/each}
          </select>
        </label>
        <p class="quiet">The hub reads only GitHub, through its GitHub App, and only a repository that the app can read.</p>
        {#if linkSource === 'ANIMA'}
          <button type="button" class="other" onclick={() => pickers.get('ANIMA')?.click()}><CodeIcon name="file-text" />Or choose an Anima bot file on this computer</button>
          <input type="file" accept=".json,application/json" hidden tabindex="-1" {@attach remember('ANIMA')} onchange={(event) => { const info = IMPORT_SOURCES.find((each) => each.source === 'ANIMA'); if (info !== undefined) void chosen(info, event.currentTarget.files); }} />
        {/if}
      </form>
    {/if}
    {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
  {/if}
</Modal>

{#snippet stepFooter()}
    {#if step === 'link'}
      <FormButton tone="secondary" onclick={() => (step = 'sources')}>Back</FormButton>
      <FormButton tone="primary" type="submit" form="{id}-link" busy={busy === 'link'}>Read the link</FormButton>
    {:else if step === 'sources'}
      <FormButton tone="secondary" onclick={close}>Cancel</FormButton>
    {/if}
{/snippet}

<style>
  .lead,
  .quiet,
  .problem {
    margin: 0;
    font-size: var(--code-text-small);
    line-height: var(--leading-normal);
  }

  .lead,
  .quiet {
    color: var(--code-quiet-text);
  }

  .problem {
    color: var(--status-down-text);
  }

  .from {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }

  .from > button {
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-body);
    cursor: pointer;
  }

  .from > button[aria-checked='true'] {
    border-color: var(--accent);
    background: var(--accent-tint);
    color: var(--text);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--space-16) * 3), 1fr));
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    box-sizing: border-box;
    inline-size: 100%;
    block-size: 100%;
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .card:hover:not(:disabled) {
    border-color: var(--accent);
    background: var(--surface-hover);
  }

  .card:disabled {
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }

  .card:focus-visible,
  .from > button:focus-visible,
  .other:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .card-name {
    font-size: var(--code-text-body);
    font-weight: var(--weight-medium);
  }

  .card-where {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .card-go {
    margin-block-start: auto;
    padding-block-start: var(--space-2);
    color: var(--accent);
    font-size: var(--code-text-meta);
  }

  .other {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    align-self: flex-start;
    padding: var(--space-1) 0;
    border: 0;
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-small);
    cursor: pointer;
  }

  .other:hover {
    color: var(--text);
  }

  .link {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .field input,
  .field select {
    min-block-size: var(--code-control);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
    font-size: var(--code-text-body);
  }

  .field input:focus-visible,
  .field select:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-thin) * -1);
  }
</style>
