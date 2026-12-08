<script lang="ts">
  import type { NodesRead } from './api';
  import { provideNodeChoice } from './context';
  import NodeChooser from './NodeChooser.svelte';

  // Gives the chooser its context, as the Code route does (the test mounts it, as a page with a hub).
  const { read, choose }: { read: NodesRead; choose: (device: string) => void } = $props();
  // svelte-ignore state_referenced_locally -- the context is given once, as the route gives it.
  provideNodeChoice({ read, choose });
</script>

<NodeChooser />
