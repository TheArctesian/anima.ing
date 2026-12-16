<script lang="ts">
  import type { SharedMap } from '../shared.svelte';

  let { shared, device }: { shared: SharedMap; device: string } = $props();
  const enabled = $derived(shared.entries.find((row) => row.deviceId === device)?.automaticLocation ?? true);
  let busy = $state(false);
  let failed = $state(false);

  async function change(): Promise<void> {
    busy = true;
    failed = !await shared.automatic(device, !enabled);
    busy = false;
  }
</script>

<div class="atlas-form-actions">
  <label><input type="checkbox" checked={enabled} disabled={busy || shared.unavailable}
    onchange={(event) => { event.currentTarget.checked = enabled; void change(); }} />
    Automatic approximate location
  </label>
  <span>Saved immediately on the hub for this device. Uses its cloud region or public IP via IP Guide.
    A VPN can change the estimate. Precise sharing and saved pins are separate.</span>
  {#if failed}<span role="alert">The hub could not save automatic location.</span>{/if}
</div>
