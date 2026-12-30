<script lang="ts">
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import MachineUpdateBanner from './machines/banner/MachineUpdateBanner.svelte';
  import UpdateBanner from './UpdateBanner.svelte';
  import WebBuildNotice from './web/WebBuildNotice.svelte';

  const sessions = useSessions();
</script>

<UpdateBanner />
<MachineUpdateBanner />
<WebBuildNotice liveSessions={() => sessions.tabs.length > 0} />
