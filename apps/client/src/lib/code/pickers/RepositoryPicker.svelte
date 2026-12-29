<script lang="ts">
  import { composes } from '../composer/picker/keys';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ChipPicker from './ChipPicker.svelte';
  import { chosenRepository, repositoryGroups, shortName, type PickerProject, type RepositoryChoice } from './repositories';
  import './options.css';

  interface Props {
    projects: readonly PickerProject[];
    /** The chosen repository, by the IDs of its project and itself; empty IDs when none is chosen. */
    projectId: string;
    repositoryId: string;
    onChoose: (choice: RepositoryChoice) => void;
    invalid?: boolean;
    /** The chip shows this in place of a choice, and cannot open: the repository of a folder that a node offered. */
    fixed?: string | null;
    open?: boolean;
  }

  let { projects, projectId, repositoryId, onChoose, invalid = false, fixed = null, open = $bindable(false) }: Props = $props();
  const id = $props.id();
  let query = $state('');
  const groups = $derived(repositoryGroups(projects, query));
  const chosen = $derived(chosenRepository(projects, projectId, repositoryId));
  const value = $derived(fixed ?? (chosen === undefined ? '' : shortName(chosen.fullName)));

  $effect(() => {
    if (!open) query = '';
  });

  /** Enter in the search takes the first repository that it shows; ArrowDown goes into the list. */
  function onsearchkey(event: KeyboardEvent, close: (back: boolean) => void): void {
    if (composes(event)) return;
    if (event.key !== 'Enter') return;
    event.preventDefault();
    const first = groups[0]?.repositories[0];
    if (first === undefined) return;
    onChoose(first);
    close(true);
  }
</script>

<!-- The repository of a bot or a session (THR-293): grouped by project group, "Ungrouped" last, with search. -->
<ChipPicker label="Repository" {value} empty="Choose a repository" icon="folder-git-2" {invalid} width={5.5} disabled={fixed !== null} bind:open>
  {#snippet panel(close)}
    <label class="pick-search">
      <CodeIcon name="search" />
      <input type="text" data-autofocus aria-label="Search repositories" aria-controls="{id}-list" placeholder="Search repositories" autocomplete="off" spellcheck="false" bind:value={query} onkeydown={(event) => onsearchkey(event, close)} />
    </label>
    <div class="pick-list" id="{id}-list" role="listbox" aria-label="Repositories">
      {#each groups as group, index (group.name)}
        <div role="group" aria-labelledby="{id}-group-{index}">
          <p class="pick-group" id="{id}-group-{index}">{group.name}</p>
          {#each group.repositories as choice (`${choice.projectId}/${choice.repositoryId}`)}
            {@const on = choice.projectId === projectId && choice.repositoryId === repositoryId}
            <button type="button" class="pick-option" role="option" tabindex="-1" aria-selected={on} onclick={() => { onChoose(choice); close(true); }}>
              <span class="pick-name pick-mono" title={choice.fullName}>{choice.fullName}</span>
              {#if on}<span class="pick-check"><CodeIcon name="check" /></span>{/if}
            </button>
          {/each}
        </div>
      {/each}
    </div>
    {#if groups.length === 0}<p class="pick-quiet">{query.trim() === '' ? 'The hub has no repository yet. Add a project in Projects.' : 'No repository matches.'}</p>{/if}
  {/snippet}
</ChipPicker>
