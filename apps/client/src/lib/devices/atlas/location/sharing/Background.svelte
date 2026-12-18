<script lang="ts">
  import type { SharedMap } from '../shared.svelte';
  import { words } from '../evidence/words';

  let { shared, device }: { shared: SharedMap; device: string } = $props();
  const entry = $derived(shared.byId.get(device));
  const enabled = $derived(entry?.automaticLocation ?? true);
  const sharing = $derived(entry?.shareLocation ?? false);
  let busy = $state(false);
  let failed = $state(false);

  async function change(input: { automaticLocation: boolean } | { shareLocation: boolean }): Promise<void> {
    busy = true;
    failed = !await shared.consent(device, input);
    busy = false;
  }
</script>

<div class="atlas-form-actions">
  <label><input type="checkbox" checked={enabled} disabled={busy || shared.loading || shared.unavailable}
    onchange={(event) => { event.currentTarget.checked = enabled; void change({ automaticLocation: !enabled }); }} />
    {words.allow}
  </label>
  <span>{words.explain}</span>
  <label><input type="checkbox" checked={sharing}
    disabled={busy || !entry || !enabled || (!sharing && entry.locationStatus === 'withdrawn')}
    onchange={(event) => { event.currentTarget.checked = sharing; void change({ shareLocation: !sharing }); }} />
    {words.share}
  </label>
  <span>{words.explainSharing}</span>
  {#if failed}<span role="alert">{words.failed}</span>{/if}
</div>
