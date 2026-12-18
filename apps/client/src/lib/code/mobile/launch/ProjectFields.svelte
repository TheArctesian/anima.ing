<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import SharedSignIn from '../../nodes/workspace/SharedSignIn.svelte';
  import Model from '../../nodes/workspace/preference/Model.svelte';
  import type { StartTarget } from '../api';
  import type { RecoveryScope } from '../remote/recovery';
  import type { Destination } from '../../nodes/workspace/phone';
  import { programName } from '$lib/agent-threads/thread';
  import { dedicated, targetKey } from './targets';

  const projectId = $props.id();
  let { selected, node, scope, machines, roots, nodes, parents, suggestions, validName, locked, fetching,
    newProject, chooseNode, projectName = $bindable(), sharedSource = $bindable(), sharing = $bindable() }: {
    selected: StartTarget | null; node: Destination | null; scope: RecoveryScope; machines: ReadonlyMap<string, string>;
    roots: StartTarget[]; parents: StartTarget[]; nodes: Destination[]; suggestions: string[]; validName: boolean; locked: boolean; fetching: boolean;
    newProject: (target: StartTarget) => void; chooseNode: (target: Destination) => void;
    projectName: string; sharedSource: string | null; sharing: boolean;
  } = $props();
</script>

      <div class="new-project">
        <label>Run on
          <span class="computer">
            <span aria-hidden="true">{node?.name ?? (selected && machines.get(selected.device)) ?? 'Computer'} · {programName((node ?? selected)?.program ?? 'codex')}</span>
            <CodeIcon name="chevron-down" />
          <select aria-label="Run on" disabled={locked || fetching || sharing || scope.files.files.length > 0} value={node ? JSON.stringify(node) : selected ? targetKey(parents[0] ?? selected) : ''}
            onchange={(event) => {
              const next = roots.find((target) => targetKey(target) === event.currentTarget.value);
              if (next) newProject(next);
              const managed = nodes.find((item) => JSON.stringify(item) === event.currentTarget.value);
              if (managed) chooseNode(managed);
            }}>
            {#each roots as target (targetKey(target))}
              <option value={targetKey(target)}>{machines.get(target.device) ?? target.device} · {programName(target.program)} · {target.folder}</option>
            {/each}
            {#each nodes as item (JSON.stringify(item))}
              <option value={JSON.stringify(item)}>{item.name} · {programName(item.program)}</option>
            {/each}
          </select>
          </span>
        </label>
        {#if node}
          {#key node}
            <SharedSignIn target={node} {machines} {scope} bind:selected={sharedSource} bind:busy={sharing} />
          {/key}
        {/if}
        {#if selected && parents.length > 1}
          <label>Location
            <span class="computer">
              <span aria-hidden="true" title={selected.folder}>{!parents[0] || !dedicated(parents[0]) ? selected.folder : selected.folder === parents[0]?.folder ? 'Workspace' : selected.folder.slice((parents[0]?.folder.length ?? 0) + 1)}</span>
              <CodeIcon name="chevron-down" />
              <select aria-label="Project location" value={targetKey(selected)} disabled={locked || fetching || scope.files.files.length > 0}
                onchange={(event) => {
                  const folder = parents.find((item) => targetKey(item) === event.currentTarget.value);
                  if (folder) newProject(folder);
                }}>
                {#each parents as item (targetKey(item))}
                  <option value={targetKey(item)}>{item.folder}</option>
                {/each}
              </select>
            </span>
          </label>
        {/if}
        <div class="name-heading">
          <label for={projectId}>Project name</label>
          {#if node}{#key node}<Model {scope} target={{ ...node, project: projectName.trim(), source: sharedSource || undefined }} />{/key}{/if}
        </div>
        <input id={projectId} list="saved-projects" aria-label="Project name" bind:value={projectName} disabled={locked} placeholder="My project" autocapitalize="off" maxlength="80" />
        <datalist id="saved-projects">
          {#each suggestions as name (name)}<option value={name}></option>{/each}
        </datalist>
        {#if suggestions.includes(projectName.trim())}
          {#if !node}<small>Continue in {projectName.trim()} on this computer.</small>{/if}
        {:else if projectName && !validName}<p role="status">Start with a letter or number. Use letters, numbers, spaces, periods, dashes or underscores.</p>{/if}
        {#if node && sharedSource === '' && !suggestions.includes(projectName.trim())}
          <small>Runs in a private workspace on {node.name}.</small>
        {:else if selected && parents.length <= 1}<small>Location · {selected.folder}</small>{/if}

      </div>

<style>
  .name-heading { display: flex; flex-wrap: wrap; gap: var(--space-2); align-items: center; justify-content: space-between; }
  .new-project, .new-project :global(label) { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-2); min-inline-size: 0; }
  .new-project :global(:is(select, input)) { font: inherit; inline-size: 100%; box-sizing: border-box; font-size: max(1rem, var(--text-lg)); color: var(--text); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); background: var(--surface-raised); min-block-size: var(--target-min-touch); padding-inline: var(--space-3); min-inline-size: 0; }
  .new-project :global(small) { font-size: var(--text-sm); overflow-wrap: anywhere; color: var(--text-secondary); }
  .new-project :global(.computer) { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); border-radius: var(--radius-md); background: var(--surface-raised); padding: var(--space-2) var(--space-3); box-sizing: border-box; overflow-wrap: anywhere; }
  .new-project :global(.computer:focus-within) { outline: var(--border-thin) solid var(--focus-ring); }
  .new-project :global(.computer select) { position: absolute; inset: 0; opacity: 0; inline-size: 100%; block-size: 100%; cursor: pointer; }
  .new-project { gap: var(--space-4); overflow-wrap: anywhere; }
  @media (width <= 22rem) {
    .new-project { gap: var(--space-2); }
    .new-project :global(label) { gap: var(--space-1); }
    .new-project :global(.computer) { padding: var(--space-1) var(--space-2); }
  }
  .new-project :global(button) { min-block-size: var(--target-min-touch); }
</style>
