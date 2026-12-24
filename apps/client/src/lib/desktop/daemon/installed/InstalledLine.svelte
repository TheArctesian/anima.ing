<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { daemonInstalledNow } from '../state.svelte';
</script>

<Toast
  tone="success"
  title={daemonInstalledNow.shown ? 'Daemon installed' : null}
  dismiss={() => (daemonInstalledNow.shown = false)}
>
  <span>This computer now reports metrics, tools and AI agent usage counts to this hub.</span>
</Toast>
