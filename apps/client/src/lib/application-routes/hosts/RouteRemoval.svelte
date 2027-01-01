<script lang="ts">
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { ApplicationRoute } from '../api';
  import { removalBody, removalDetails } from '../checks';
  import { deviceName, target } from '../route';
  import type { RoutesStore } from '../store.svelte';

  /** The question before a route is removed, from its row or from its details. */
  const { store, route, open, onclose }: { store: RoutesStore; route: ApplicationRoute; open: boolean; onclose: () => void } = $props();

  async function remove(): Promise<HubResult<string>> {
    const answer = await store.remove(route.id);
    if (answer.ok) onclose();
    return answer;
  }
</script>

<ConfirmModal
  reflow
  solid
  {open}
  title="Remove {route.name}?"
  body={removalBody(route, target(route, store.deviceNames))}
  lines={removalDetails(route, store.routes, deviceName(route, store.deviceNames))}
  confirmLabel="Remove route"
  onConfirm={remove}
  onCancel={onclose}
/>
