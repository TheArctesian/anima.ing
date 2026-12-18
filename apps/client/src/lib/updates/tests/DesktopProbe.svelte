<script lang="ts">
  import type { Sessions } from '$lib/sessions/sessions.svelte';
  import { provideDesktopUpdates } from '../desktop.svelte';
  import { useUpdates } from '../updates.svelte';

  const { sessions = { tabs: [] } }: { sessions?: Pick<Sessions, 'tabs'> } = $props();
  // svelte-ignore state_referenced_locally
  provideDesktopUpdates(sessions);
  const updates = useUpdates();
</script>

<p data-update-state>{updates.snapshot.state.kind}</p>
<button type="button" data-restart onclick={() => void updates.restart().catch(() => undefined)}>Restart to update</button>
