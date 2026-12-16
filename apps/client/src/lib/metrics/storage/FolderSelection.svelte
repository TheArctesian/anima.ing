<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { SAVE_FOLDERS } from './api';

  const { deviceId, folderIds, folders, saved }: {
    deviceId: string;
    folderIds: string[] | null;
    folders: readonly { id: string; path: string }[];
    saved: (ids: string[] | null) => void;
  } = $props();
  const hub = useHub();
  let editing = $state(false);
  let selected = $state<string[]>([]);
  let pending = $state(false);
  let message = $state('');
  const summary = $derived(folderIds === null ? 'Automatic' : folderIds.length ? folderIds.length + ' selected' : 'Paused');

  function begin() {
    selected = folderIds?.slice() ?? folders.map(folder => folder.id);
    editing = true;
    message = '';
  }

  async function apply(ids: string[] | null) {
    pending = true;
    const result = await hub.request(SAVE_FOLDERS, { deviceId, folderIds: ids }).catch(() => null);
    pending = false;
    if (!result?.ok || !result.value.setStorageFolders) {
      message = 'Could not save the folder selection. Try again.';
      return;
    }
    saved(ids);
    editing = false;
    message = 'Saved to the hub. Measurements update after the device checks in.';
  }
</script>

<section aria-label="Storage folders">
  <div>
    <strong>Folders</strong>
    <span>{summary}</span>
    {#if !editing}
      <button type="button" tabindex="0" onclick={begin}>Edit folders</button>
    {/if}
  </div>
  {#if editing}
    <fieldset disabled={pending}>
      <legend>Measure folders on this device</legend>
      <p>Automatic includes all discovered folders. A custom selection stays fixed when new folders appear.</p>
      <div>
        {#each folders as folder (folder.id)}
          <label><input type="checkbox" bind:group={selected} value={folder.id} /> {folder.path}</label>
        {:else}
          <span>No folders reported yet. You can still pause or restore automatic measurement.</span>
        {/each}
      </div>
      <div>
        {#if folders.length}
          <button type="button" tabindex="0" onclick={() => apply(selected.filter(id => folders.some(f => f.id === id)))}>Save selection</button>
        {/if}
        <button type="button" tabindex="0" onclick={() => apply(null)}>Use automatic</button>
        <button type="button" tabindex="0" onclick={() => apply([])}>Pause measurements</button>
        <button type="button" tabindex="0" onclick={() => { editing = false; message = ''; }}>Cancel</button>
      </div>
    </fieldset>
  {/if}
  {#if message}<p role="status">{message}</p>{/if}
</section>

<style>
  section { font-size: var(--text-sm); color: var(--text-secondary); overflow-wrap: anywhere; }
  div { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  strong, label { color: var(--text); }
  fieldset { min-inline-size: 0; border: var(--border-thin) solid var(--border-subtle); padding: var(--space-3); }
  fieldset div + div { margin-block-start: var(--space-3); }
  button { cursor: pointer; font: inherit; padding: var(--space-2); border: none; color: var(--accent); background: var(--surface-selected); }
  input { accent-color: var(--accent); }
</style>
