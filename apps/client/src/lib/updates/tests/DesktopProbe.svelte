<script lang="ts">
  import type { Hub } from '$lib/hub/hub';
  import type { Sessions } from '$lib/sessions/sessions.svelte';
  import { provideDesktopUpdates } from '../desktop.svelte';
  import { useUpdates } from '../updates.svelte';

  // The idle restart reads the hub only when this computer runs one; the probe has none.
  const { hub = {} as Hub, sessions = { tabs: [] } }: { hub?: Hub; sessions?: Pick<Sessions, 'tabs'> } = $props();
  // svelte-ignore state_referenced_locally
  provideDesktopUpdates(hub, sessions);
  const updates = useUpdates();
</script>

<p data-update-state>{updates.snapshot.state.kind}</p>
<button type="button" data-restart onclick={() => void updates.restart().catch(() => undefined)}>Restart to update</button>
