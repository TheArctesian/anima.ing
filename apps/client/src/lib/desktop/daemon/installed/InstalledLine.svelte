<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { daemonInstalledNow } from '../state.svelte';
</script>

<Toast
  tone="success"
  title={daemonInstalledNow.shown ? 'Your daemon is installed' : null}
  dismiss={() => (daemonInstalledNow.shown = false)}
>
  <span>This computer now reports metrics, installed tools and AI agent usage counts to your hub.</span>
</Toast>
