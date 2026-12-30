<script lang="ts">
  import KeepPage from '$lib/page/workspace/KeepPage.svelte';
  import ProjectsPage from './ProjectsPage.svelte';
  import { snapshot as view } from './view';

  export const snapshot = view;
</script>

<KeepPage content={ProjectsPage} />
