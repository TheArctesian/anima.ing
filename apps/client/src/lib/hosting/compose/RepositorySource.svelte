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
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { isCommit, type ApplyCalls, type SourceRepository } from './api';

  interface Props {
    calls: Pick<ApplyCalls, 'repositories'>;
    source: Source;
  }

  let { calls, source = $bindable() }: Props = $props();
  let repositories = $state.raw<readonly SourceRepository[] | null>(null);
  let problem = $state('');
  const commit = $derived(isCommit(source.ref.trim()));
  const branch = $derived(source.ref.trim() === '' ? 'the branch' : source.ref.trim());

  $effect(() => {
    if (commit && source.follow !== 'PINNED') source.follow = 'PINNED';
  });

  onMount(async () => {
    const answer = await calls.repositories();
    if (!answer.ok) {
      repositories = [];
      problem = answer.error.message;
      return;
    }
    repositories = answer.value;
    if (repositories.length === 1 && source.repository === '') source.repository = repositories[0]?.id ?? '';
  });
</script>

{#if repositories === null}
  <p role="status">Finding repositories…</p>
{:else if repositories.length === 0 && problem === ''}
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
  {#if source.follow === 'AUTO'}
    <p class="warn" role="note">Auto applies each new commit of {branch} without you. Anyone who can push to it controls what this device runs. A force-push, a refused rule or a new variable still waits for you.</p>
  {/if}
  <p class="note">The hub reads the file at the commit that the branch names now and applies that commit. The environment file comes only from you, never from the repository.</p>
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
