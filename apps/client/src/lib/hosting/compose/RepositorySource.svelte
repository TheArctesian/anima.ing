<script lang="ts" module>
  import type { ApplicationFollow } from '$lib/hub/generated/graphql';

  /** Where the Compose file is read from; the dialog owns it and this form fills it in. */
  export interface Source {
    repository: string;
    ref: string;
    path: string;
    follow: ApplicationFollow;
  }
</script>

<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { isCommit, type ApplyCalls, type SourceRepository } from './api';

  interface Props {
    calls: Pick<ApplyCalls, 'repositories' | 'sourceBranches'>;
    source: Source;
  }

  let { calls, source = $bindable() }: Props = $props();
  let repositories = $state.raw<readonly SourceRepository[] | null>(null);
  let problem = $state('');
  let nextRepository = $state<string | null>(null);
  let loadingRepositories = $state(false);
  let prior = '';
  let active = true;
  let fields = $state<HTMLDivElement>();
  let loadingBranch = $state(false);
  let preview = $state.raw<{
    repository: string; branch: string; path: string;
    sha: string | null; checkedAt: string | null; stale: boolean;
    next: string | null; problem: string;
  } | null>(null);
  const activePreview = $derived(preview?.repository === source.repository
    && preview.branch === source.ref.trim() && preview.path === source.path.trim() ? preview : null);
  const commit = $derived(isCommit(source.ref.trim()));
  const branch = $derived(source.ref.trim() === '' ? 'the branch' : source.ref.trim());

  $effect(() => {
    if (commit && source.follow !== 'PINNED') source.follow = 'PINNED';
  });

  function restoreRepository(choices: readonly SourceRepository[]) {
    if (source.repository !== '') return;
    if (choices.some(option => option.id === prior)) source.repository = prior;
    else if (!prior && !source.ref.trim() && choices.length === 1 && nextRepository === null) {
      source.repository = choices[0]?.id ?? '';
    }
  }

  async function loadRepositories(after?: string, restoreFocus = false): Promise<void> {
    if (loadingRepositories) return;
    loadingRepositories = true;
    problem = '';
    const answer = await calls.repositories(after);
    if (!active) return;
    loadingRepositories = false;
    if (!answer.ok) {
      repositories ??= [];
      problem = answer.error.message;
      return;
    }
    const page = answer.value;
    const existing = after === undefined ? [] : repositories ?? [];
    const merged = new SvelteMap(existing.map((entry) => [entry.id, entry]));
    for (const entry of page.choices) merged.set(entry.id, entry);
    repositories = [...merged.values()];
    nextRepository = page.next;
    restoreRepository(repositories);
    if (restoreFocus) {
      await tick();
      fields?.querySelector('select')?.focus();
    }
  }

  async function readBranch(after?: string): Promise<void> {
    if (calls.sourceBranches === undefined || loadingBranch || source.repository === '' || source.ref.trim() === '') return;
    const target = { repository: source.repository, branch: source.ref.trim(), path: source.path.trim() };
    loadingBranch = true;
    preview = null;
    const answer = await calls.sourceBranches(target.repository, { fresh: true, after });
    loadingBranch = false;
    if (!answer.ok) {
      preview = { ...target, sha: null, checkedAt: null, stale: false, next: null, problem: answer.error.message };
      return;
    }
    const { read, rows, next } = answer.value;
    const found = rows.find((entry) => entry.name === target.branch);
    const sha = found === undefined || !isCommit(found.sha) ? null : found.sha;
    preview = { ...target, sha, checkedAt: read.at, stale: read.stale, next, problem: '' };
  }

  function pinPreview(): void {
    if (activePreview === null || activePreview.stale || activePreview.sha === null) return;
    source.ref = activePreview.sha;
    source.follow = 'PINNED';
  }

  onMount(() => {
    // A draft may outlive the picker. Revalidate the same ID before enabling apply.
    prior = source.repository;
    source.repository = '';
    void loadRepositories();
    return () => { active = false; };
  });
</script>

{#if repositories === null}
  <p role="status">Finding repositories…</p>
{:else if repositories.length === 0 && nextRepository === null && problem === '' && !loadingRepositories}
  <p>No repository of a project is ready. Connect a GitHub account in Projects first.</p>
{:else}
  <h3>Requested revision</h3>
  <div class="grid" bind:this={fields}>
    <label class="field">Repository
      <Select bind:value={source.repository}>
        <option value="" disabled>Choose a repository</option>
        {#each repositories as option (option.id)}<option value={option.id}>{option.fullName}</option>{/each}
      </Select>
    </label>
    <label class="field">Branch or commit
      <Input bind:value={source.ref} placeholder="main" autocapitalize="none" spellcheck={false} />
    </label>
    <label class="field">Path
      <Input bind:value={source.path} placeholder="compose.yaml" autocapitalize="none" spellcheck={false} />
    </label>
    <label class="field">Follow the branch
      <Select bind:value={source.follow} disabled={commit}>
        <option value="PINNED">Pinned</option>
        <option value="REVIEW">Review</option>
        <option value="AUTO">Auto</option>
      </Select>
    </label>
  </div>
  {#if source.follow === 'AUTO'}
    <p class="warn" role="note">Auto applies each new commit of {branch} without you. Anyone who can push to it controls what this device runs. A force-push, a refused rule or a new variable still waits for you.</p>
  {/if}
  {#if commit}
    <p class="note">The Hub reads the Compose path at this pinned commit. <code>{source.ref.trim()}</code></p>
  {:else}
    <p class="note">The Hub reads the branch head at submission. Pin a commit to deploy the version you reviewed.</p>
  {/if}
  {#if calls.sourceBranches !== undefined && !commit && source.repository !== '' && source.ref.trim() !== '' && source.path.trim() !== ''}
    <section class="preview" aria-label="Branch observation">
      <div class="row">
        <h3>Observed branch head</h3>
        <FormButton size="sm" busy={loadingBranch} onclick={() => void readBranch()}>Read branch commit</FormButton>
      </div>
      {#if activePreview !== null}
        {#if activePreview.problem !== ''}
          <p role="alert">{activePreview.problem}</p>
        {:else if activePreview.stale}
          <p role="status">The latest branch read failed. The Hub returned an earlier observation.</p>
        {:else if activePreview.sha === null}
          <p role="status">This page contains no exact match for {activePreview.branch}.</p>
          {#if activePreview.next !== null}
            <FormButton size="sm" onclick={() => void readBranch(activePreview?.next ?? undefined)}>Read next branch page</FormButton>
          {/if}
        {:else}
          <p><code>{activePreview.branch}</code> · <code>{activePreview.path}</code></p>
          <code>{activePreview.sha}</code>
        {/if}
        {#if activePreview.checkedAt !== null}
          <p class="note">Branch observed <time datetime={activePreview.checkedAt}>{new Date(activePreview.checkedAt).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })}</time>.</p>
        {/if}
        {#if !activePreview.stale && activePreview.sha !== null}
          <FormButton size="sm" onclick={pinPreview}>Use this commit</FormButton>
        {/if}
      {:else if !loadingBranch}
        <p class="note">Read the current commit before deciding whether to pin it.</p>
      {/if}
    </section>
  {/if}
{/if}
{#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
{#if nextRepository !== null || (repositories !== null && (problem !== '' || loadingRepositories))}
  <div class="repository-read">
    <FormButton busy={loadingRepositories} onclick={() => void loadRepositories(nextRepository ?? undefined, true)}>
      {nextRepository !== null ? 'More repositories' : 'Read repositories again'}
    </FormButton>
  </div>
{/if}

<style>
  @media (max-width: 767.98px) {
    .grid, .repository-read { --control-md: var(--target-min-touch); }
    .preview { --control-sm: var(--target-min-touch); }
    .repository-read :global(button) { inline-size: 100%; }
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--space-3);
  }

  .field {
    min-inline-size: 0;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--space-2);
  }

  h3, p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h3 { font-size: var(--text-md); }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-2);
    inline-size: 100%;
  }

  .preview {
    padding: var(--space-3) var(--space-4);
    background: var(--surface-sunken);
    border-radius: var(--radius-lg);
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
  }

  code { font-family: var(--font-mono); }

  .note {
    color: var(--text-secondary);
  }

  .warn {
    color: var(--status-warning-text);
  }

  .error {
    color: var(--status-down-text);
  }
</style>
