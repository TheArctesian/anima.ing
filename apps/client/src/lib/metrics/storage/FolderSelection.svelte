<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import FolderBrowser from './FolderBrowser.svelte';
  import { SAVE_FOLDERS } from './api';

  const { deviceId, folderIds, savedIds, folders, saved }: {
    deviceId: string;
    savedIds: string[] | null;
    folderIds: string[] | null;
    folders: readonly { id: string; path: string }[];
    saved: (ids: string[] | null) => void;
  } = $props();
  const hub = useHub();
  interface Folder { id: string; path: string }
  let additions = $state<Folder[]>([]);
  let browsing = $state(false);
  const options = $derived([...folders, ...additions.filter(a => !folders.some(f => f.id === a.id))]);
  let editing = $state(false);
  let selected = $state<string[]>([]);
  let pending = $state(false);
  let message = $state('');
  const summary = $derived(folderIds === null ? 'Automatic' : folderIds.length ? folderIds.length + ' selected' : 'Paused');

  function begin() {
    selected = savedIds?.slice() ?? folders.map(folder => folder.id);
    browsing = false;
    editing = true;
    message = '';
  }

  function choose(folder: Folder, on = true) {
    message = '';
    if (!on) {
      selected = selected.filter(id => id !== folder.id);
      return;
    }
    const conflicts = options.filter(f => selected.includes(f.id) &&
      (f.path.startsWith(folder.path + '/') || folder.path.startsWith(f.path + '/')));
    const keep = selected.filter(id => !conflicts.some(f => f.id === id));
    if (keep.length >= 10) {
      message = 'Choose up to ten folders. Uncheck one before adding another.';
      return;
    }
    if (conflicts.length) message = 'To avoid counting twice, this replaces ' + conflicts.map(f => f.path).join(', ') + '.';
    if (!options.some(f => f.id === folder.id)) additions.push(folder);
    selected = [...keep, folder.id];
  }

  async function apply(ids: string[] | null) {
    pending = true;
    const result = await hub.request(SAVE_FOLDERS, { deviceId, folderIds: ids }).catch(() => null);
    pending = false;
    if (!result?.ok || !result.value.setStorageFolders) {
      message = 'Could not save the folder selection. Try again.';
      return;
    }
    if (ids === null) additions = [];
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
      {#if folderIds?.length === 0}
        <button type="button" disabled={pending} onclick={() => apply(savedIds)}>Resume measurements</button>
      {/if}
      <button type="button" disabled={pending} tabindex="0" onclick={begin}>Edit folders</button>
    {/if}
  </div>
  {#if editing}
    <fieldset disabled={pending}>
      <legend>Measure folders on this device</legend>
      <p>Automatic includes all discovered folders. A custom selection stays fixed when new folders appear.</p>
      <div>
        {#each options as folder (folder.id)}
          <label><input type="checkbox" checked={selected.includes(folder.id)} onchange={(e) => choose(folder, e.currentTarget.checked)} /> {folder.path}</label>
        {:else}
          <span>No folders reported yet. Browse the device to add one.</span>
        {/each}
      </div>
      <div>
        <button type="button" aria-expanded={browsing} onclick={() => browsing = !browsing}>{browsing ? 'Close browser' : 'Browse folders'}</button>
        <span>{selected.length} of 10 selected</span>
      </div>
      {#if browsing}<FolderBrowser {deviceId} {selected} add={choose} />{/if}
      <div>
        {#if options.length}
          <button type="button" tabindex="0" disabled={!selected.length} onclick={() => apply(selected)}>Save selection</button>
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
