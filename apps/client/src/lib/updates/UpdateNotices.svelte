<script lang="ts">
  import { useSessions } from '$lib/sessions/sessions.svelte';
  import UpdateBanner from './UpdateBanner.svelte';
  import WebBuildNotice from './web/WebBuildNotice.svelte';

  const sessions = useSessions();
</script>

<!-- The desktop app offers its own update; a page in a browser offers the new build of the web client (UPD-001, UPD-016). -->
<UpdateBanner />
<WebBuildNotice liveSessions={() => sessions.tabs.length > 0} />
