<script lang="ts">
  import { resolve } from '$app/paths';
  import { usePage } from '$lib/page/workspace/context';
  const page = usePage();
  import RecoveryView from '$lib/hosting/recovery/RecoveryView.svelte';

  const device = $derived(page.url.searchParams.get('device') ?? '');
  const application = $derived(page.url.searchParams.get('application') ?? '');
</script>

<a class="back" href={resolve('/hosting')}>Back to Applications</a>
{#key [device, application].join(':')}
  <RecoveryView {device} {application} />
{/key}

<style>
  .back {
    display: inline-block;
    margin-block-end: var(--space-3);
    color: var(--accent);
  }
</style>
