<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { daemonInstalledNow } from '../state.svelte';
</script>

<Toast
  tone="success"
  title={daemonInstalledNow.shown ? 'The daemon is installed on this computer' : null}
  dismiss={() => (daemonInstalledNow.shown = false)}
>
  <span>It reports its metrics, its tools and the use counts of its AI agents to this hub.</span>
</Toast>
