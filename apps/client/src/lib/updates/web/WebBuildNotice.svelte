<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { webBuildWatch } from './start';

  const { liveSessions }: { liveSessions: () => boolean } = $props();

  // Only a page in a browser watches; the desktop shell has its own updates (UPD-001, UPD-016, R-895).
  const build = webBuildWatch(() => liveSessions());
  $effect(() => build?.start());
</script>

<Toast
  tone="update"
  title={build?.notice ?? null}
  action={{ label: 'Reload', run: () => build?.reload() }}
  dismiss={() => build?.close()}
/>
