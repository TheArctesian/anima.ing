<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  import { onMount } from 'svelte';
  import { projectsApi } from '$lib/projects/api';
  import ProjectsScreen from '$lib/projects/ProjectsScreen.svelte';
  import { SharedProjectGroups } from '$lib/projects/groups/shared.svelte';
  import { ProjectsStore } from '$lib/projects/store.svelte';
  import { useHub } from '$lib/hub/context';
  import { showView } from './view';
  import { isOnThisComputer } from '$lib/hub/hub';

  import { activityReader } from '$lib/projects/activity/api';

  const panelPage = usePage();
  const hub = useHub();
  const activity = activityReader(hub);
  const store = new ProjectsStore(projectsApi(hub));
  $effect(() => store.connect(hub));
  let screen: ReturnType<typeof ProjectsScreen>;
  onMount(() => showView(screen));
  const projectGroups = new SharedProjectGroups(hub, localStorage);
  onMount(() => {
    void store.load();
    void projectGroups.refresh();
    const refresh = () => {
      if (panelPage.active && document.visibilityState === 'visible' && !projectGroups.busy) void projectGroups.refresh();
    };
    const timer = window.setInterval(refresh, 30_000);
    document.addEventListener('visibilitychange', refresh);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', refresh);
    };
  });
</script>

<ProjectsScreen bind:this={screen} {activity} {store} {projectGroups} keyFileOnly={isOnThisComputer(hub.address)} />
