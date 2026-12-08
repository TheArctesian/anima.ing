<script lang="ts">
  import type { NodesRead } from './api';
  import { provideNodeChoice } from './context';
  import NodeChooser from './NodeChooser.svelte';

  // Gives the chooser its context, as the Code route does (the test mounts it, as a page with a hub).
  const { read, choose }: { read: NodesRead; choose: (device: string) => void } = $props();
  provideNodeChoice({ read: () => read(), choose: (device) => { choose(device); } });
</script>

<NodeChooser />
