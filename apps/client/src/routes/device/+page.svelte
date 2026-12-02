<script lang="ts">
  import { resolve } from '$app/paths';
  import Sessions from '$lib/access/device/Sessions.svelte';
  import Approval from '$lib/access/device/Approval.svelte';
</script>

<svelte:head><title>Approve command line · Anima</title></svelte:head>
<div class="command-line">
<a class="back" href={resolve('/settings#settings-account')}>← Back to Settings</a>
<Approval />
<Sessions />

</div>
<style>
  .command-line { max-inline-size: var(--content-form); margin-inline: auto; padding: var(--space-6); }
  .back { display: inline-flex; align-items: center; min-block-size: var(--target-min-touch); color: var(--accent); }
</style>
