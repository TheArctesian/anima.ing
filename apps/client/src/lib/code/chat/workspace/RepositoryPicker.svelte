<script lang="ts">
  import type { Snippet } from 'svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { WorkspaceRepository } from '$lib/agent-threads/workspace/repositories';

  type Scope = Snippet<[selected: WorkspaceRepository | undefined, primary: WorkspaceRepository | undefined]>;

  interface Props {
    live: LiveThreads;
    thread: string;
    registeredFolder: string | undefined;
    label?: string;
    remembered?: { repository?: string | undefined };
    header?: Scope;
    children: Scope;
  }

  const { live, thread, registeredFolder, label = 'Repository', remembered, header, children }: Props = $props();
  const picker = $props.id();
  let repositories = $state.raw<readonly WorkspaceRepository[]>([]);
  let choice = $state<string | null>();
  let loaded = $state(false);
  const primary = $derived(repositories.find((entry) => entry.folder === registeredFolder));
  const requested = $derived(choice === null ? undefined : choice ?? remembered?.repository);
  const current = $derived(requested === undefined ? primary : repositories.find((entry) => entry.name === requested));
  const selected = $derived(primary !== undefined && current !== primary ? current : undefined);

  function select(name: string | undefined): void {
    choice = name ?? null;
    if (remembered !== undefined) remembered.repository = name === primary?.name ? undefined : name;
  }

  export function usePrimary(): void { select(undefined); }

  $effect(() => {
    const folder = registeredFolder;
    if (folder === undefined) {
      repositories = [];
      loaded = false;
      return;
    }
    if (live.linked !== true) return;
    let fresh = true;
    void live.call({ call: 'workspace_repository', thread, read: 'list' }).then((answer) => {
      if (!fresh) return;
      loaded = true;
      repositories = answer.ok && answer.outcome.outcome === 'workspace_repositories' &&
        answer.outcome.repositories.some((entry) => entry.folder === folder) ? answer.outcome.repositories : [];
    });
    return () => { fresh = false; };
  });
</script>

<div class="repository-workspace">
  {#if primary !== undefined && repositories.length > 1}
    <div class="repository-picker">
      <label for={picker}>{label}</label>
      <Select id={picker} value={current?.name} data-own-keys onchange={(event) => select(event.currentTarget.value)}>
        {#each repositories as entry (entry.name)}
          <option value={entry.name}>{entry.name}</option>
        {/each}
      </Select>
    </div>
  {/if}
  {#if requested === undefined || current !== undefined}{@render header?.(selected, primary)}{/if}
  <div class="repository-panel">
    {#if !loaded && remembered?.repository !== undefined && registeredFolder !== undefined}
      <p role="status">{live.linked === true ? 'Reading terminal repositories…' : 'Reconnect the runner to open this terminal.'}</p>
    {:else if requested !== undefined && current === undefined}
      <div class="repository-picker">
        <p role="status">This repository is no longer available to the thread.</p>
        <button type="button" onclick={() => select(undefined)}>Use primary repository</button>
      </div>
    {:else}
      {#key selected?.folder ?? registeredFolder}{@render children(selected, primary)}{/key}
    {/if}
  </div>
</div>

<style>
  .repository-workspace { display: flex; flex-direction: column; flex: 1; min-block-size: 0; min-inline-size: 0; block-size: 100%; }
  .repository-panel { flex: 1; min-block-size: 0; min-inline-size: 0; }
  .repository-picker { display: flex; align-items: center; gap: var(--space-2); padding: var(--space-2) var(--space-3); font-size: var(--code-text-meta); }
</style>
