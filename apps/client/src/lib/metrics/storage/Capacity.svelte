<script lang="ts">
  import { formatBytes, formatPercent } from '../units';
  import type { StorageDrive } from '../api';
  import { LEGACY_IOS_DISK_MOUNT } from './storage';
  import { useHub } from '$lib/hub/context';
  import { REPORT, allocation, mountKey, type Report } from './api';
  import FolderSelection from './FolderSelection.svelte';
  import DeviceDocker from './DeviceDocker.svelte';

  const { drives, deviceId, at }: { drives: readonly StorageDrive[]; deviceId: string; at: string | number | Date | null | undefined } = $props();
  const hub = useHub();
  let snapshot = $state.raw<Report>(null);
  let folderIds = $state.raw<string[] | null>(null);
  let savedIds = $state.raw<string[] | null>(null);
  let labels = $state.raw<string[]>([]);
  const folders = $derived([...(snapshot?.folders ?? []), ...(savedIds ?? []).flatMap((id,index) =>
    snapshot?.folders.some(folder => folder.id === id) ? [] : [{id,path:labels[index] || 'Unavailable folder · ' + id.slice(0,8)}])]);
  let available = $state(false);
  let version = $state(0);
  const report = $derived(snapshot && folderIds !== null
    ? { ...snapshot, folders: snapshot.folders.filter(folder => folderIds?.includes(folder.id)) }
    : snapshot);
  $effect(() => {
    const id = deviceId;
    const revision = version;
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    async function refresh() {
      const result = await hub.request(REPORT,{id}).catch(() => null);
      if (stopped) return;
      if (revision !== version) return;
      const storage = result?.ok ? result.value.device?.storage : null;
      available = !!storage;
      snapshot = storage?.report ?? null;
      folderIds = storage?.folderIds ?? null;
      savedIds = storage?.savedFolderIds ?? null;
      labels = storage?.folderPaths ?? [];
      timer = setTimeout(() => void refresh(),60000);
    }
    void refresh();
    return () => { stopped = true; clearTimeout(timer); };
  });
  const mounts = $derived(drives.flatMap(drive => drive.mounted ? drive.mounts
    .filter(mount => drive.name !== null || mount.path !== LEGACY_IOS_DISK_MOUNT)
    .map(mount => ({ ...mount, drive: drive.name, key: JSON.stringify([drive.name,mount.path]) })) : []));
  let selected = $state('');
  let item = $state('Used');
  let docker = $state(false);
  const mount = $derived(mounts.find(one => one.key === selected) ?? mounts[0]);
  const parts = $derived.by(() => {
    const size = mount?.sizeBytes;
    const used = mount?.usedBytes;
    if (size == null || used == null || !Number.isFinite(size) || !Number.isFinite(used) || size <= 0 || used < 0 || used > size) return [];
    return allocation(mount.path,used,size,report);
  });
  const active = $derived(parts.find(p => p.label === item)?.label ?? parts[0]?.label ?? 'Capacity');
</script>

{#if available}
  {#key deviceId}
    <FolderSelection {deviceId} {folderIds} {folders} {savedIds}
      saved={(ids) => { folderIds = ids; if (ids === null || ids.length) savedIds = ids; version += 1; }} />
  {/key}
{/if}
{#if mount}
  <div class="mounts" role="group" aria-label="File systems">
    {#each mounts as one (one.key)}
      <button tabindex="0" type="button" aria-pressed={mount.key === one.key} onclick={() => { selected = one.key; item = 'Used'; }}>
        {one.drive ?? ''} {one.path}
      </button>
    {/each}
  </div>
  <div class="capacity">
    {#if parts.length}
      <div>
        <div class="map" role="group" aria-label="Space allocation">
          {#each parts as part (part.label)}
            {#if part.bytes > 0}
              <button tabindex="0" type="button" style:flex-grow={part.share} aria-pressed={active === part.label}
                aria-label={part.label + ' ' + formatBytes(part.bytes)} onclick={() => item = part.label}>
                <span>{part.label}<strong>{formatBytes(part.bytes)}</strong></span>
              </button>
            {/if}
          {/each}
        </div>
        <table>
          <thead><tr><th>Space</th><th>Share</th><th>Size</th></tr></thead>
          <tbody>
            {#each parts as part (part.label)}
              <tr class:chosen={active === part.label}>
                <td><button tabindex="0" type="button" aria-pressed={active === part.label} onclick={() => item = part.label}>{part.label}</button></td>
                <td>{formatPercent(part.share)}</td><td>{formatBytes(part.bytes)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      <p>Capacity breakdown unavailable for {mount.path}</p>
    {/if}
    <aside>
      <span>{mount.drive ?? 'File system'} / {active}</span>
      <strong>{mount.path}</strong>
      {#if mount.sizeBytes !== null}{formatBytes(mount.sizeBytes)} capacity{/if}
      {#if at != null}<p>Latest metrics · {new Date(at).toLocaleString()}</p>{/if}
      {#if report}
        <p>Storage scan · {new Date(report.sampledAt).toLocaleString()}</p>
        {#each report.folders as folder (folder.path)}
          {#if folder.mount === null || (folder.mount === mountKey(mount.path) && !parts.some(p => p.label === folder.path))}
            <p>{folder.path} · {folder.bytes == null ? 'Measurement unavailable' : formatBytes(folder.bytes) + ' · outside breakdown'}</p>
          {/if}
        {/each}
      {/if}
      {#if report?.dockerMount}<p>Docker data mount · {report.dockerMount}</p>
      {:else}<p>Docker reports usage across the device. Its data directory may be on another drive.</p>{/if}
      <button tabindex="0" type="button" aria-expanded={docker} onclick={() => docker = !docker}>{docker ? 'Close Docker' : 'Explore Docker'}</button>
    </aside>
  </div>
{:else}
  <button tabindex="0" type="button" aria-expanded={docker} onclick={() => docker = !docker}>Docker storage</button>
{/if}
{#if docker}<DeviceDocker {deviceId} />{/if}

<style>
  button { background: transparent; border: none; font: inherit; cursor: pointer; }
  .mounts,.map { display: flex; gap: var(--space-1); }
  .mounts { flex-wrap: wrap; }
  button { cursor: pointer; color: var(--accent); padding: var(--space-2); overflow-wrap: anywhere; }
  .mounts [aria-pressed=true],.chosen,aside button { background: var(--surface-selected); }
  .capacity { display: grid; gap: var(--space-4); font-variant-numeric: tabular-nums; }
  @container (min-inline-size: 42rem) { .capacity { grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); } }
  .map button { background: var(--accent-tint); color: var(--text); flex-basis: 0; min-inline-size: 0; overflow: hidden; padding: 0; block-size: calc(var(--space-16) * 2); text-align: start; }
  .map button:last-child { background: var(--surface-raised); }
  .map [aria-pressed=true] { box-shadow: inset 0 0 0 var(--border-focus) var(--accent); }
  .map span { display: block; margin: var(--space-3); white-space: nowrap; }
  strong { display: block; font-size: var(--text-lg); color: var(--text); }
  aside,th { font-size: var(--text-sm); color: var(--text-secondary); overflow-wrap: anywhere; }
  table { inline-size: 100%; text-align: end; border-collapse: collapse; }
  th,td { padding: var(--space-1); border-block-end: var(--border-thin) solid var(--border-subtle); }
  th:first-child,td:first-child { text-align: start; }
</style>
