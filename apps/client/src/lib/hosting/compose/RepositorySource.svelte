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
  import { onMount } from 'svelte';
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

  async function loadRepositories(after?: string): Promise<void> {
    if (loadingRepositories) return;
    loadingRepositories = true;
    problem = '';
    const answer = await calls.repositories(after);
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
    if (repositories.length === 1 && nextRepository === null && source.repository === '') source.repository = repositories[0]?.id ?? '';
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

  onMount(() => { void loadRepositories(); });
</script>

{#if repositories === null}
  <p role="status">Finding repositories…</p>
{:else if repositories.length === 0 && nextRepository === null && problem === ''}
  <p>No repository of a project is ready. Connect a GitHub account in Projects first.</p>
{:else}
  <div class="grid">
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
  {#if nextRepository !== null}
    <FormButton size="sm" busy={loadingRepositories} onclick={() => void loadRepositories(nextRepository ?? undefined)}>More repositories</FormButton>
  {/if}
  {#if calls.sourceBranches !== undefined && !commit && source.repository !== '' && source.ref.trim() !== '' && source.path.trim() !== ''}
    <div class="preview" aria-label="Branch observation">
      <FormButton size="sm" busy={loadingBranch} onclick={() => void readBranch()}>Read branch commit</FormButton>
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
          <p>Observed <code>{activePreview.branch}</code> at <code>{activePreview.sha}</code>.</p>
          <p>Compose path <code>{activePreview.path}</code>.</p>
          <FormButton size="sm" onclick={pinPreview}>Use this commit</FormButton>
        {/if}
        {#if activePreview.checkedAt !== null}
          <p class="note">Branch observed <time datetime={activePreview.checkedAt}>{new Date(activePreview.checkedAt).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })}</time>.</p>
        {/if}
      {/if}
    </div>
  {/if}
  {#if source.follow === 'AUTO'}
    <p class="warn" role="note">Auto applies each new commit of {branch} without you. Anyone who can push to it controls what this device runs. A force-push, a refused rule or a new variable still waits for you.</p>
  {/if}
  {#if commit}
    <p class="note">The Hub reads the Compose path at this pinned commit.</p>
  {:else}
    <p class="note">The Hub reads the branch head at submission. Use a commit SHA to hold the version you reviewed.</p>
  {/if}
  <p class="note">Supply an environment file separately in this editor.</p>
{/if}
{#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: var(--space-3);
  }

  .field {
    display: grid;
    gap: var(--space-2);
  }

  .preview {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
    overflow-wrap: anywhere;
  }

  .preview p { margin: 0; }

  .note {
    color: var(--text-secondary);
  }

  .warn {
    color: var(--status-warning-text);
  }

  .error {
    color: var(--status-down);
  }
</style>
