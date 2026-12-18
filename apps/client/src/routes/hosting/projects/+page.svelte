<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import Development from '$lib/hosting/development/Development.svelte';

  const hub = useHub();
</script>

<Development {hub} mode="projects" />
