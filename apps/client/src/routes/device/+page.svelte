<script lang="ts">
  import Sessions from '$lib/access/device/Sessions.svelte';
  import Approval from '$lib/access/device/Approval.svelte';
  import BackLink from '$lib/page/BackLink.svelte';
  import PageHeader from '$lib/page/PageHeader.svelte';
</script>

<!-- One column, as a section of Settings: approve a sign-in, then the command lines that are signed in. -->
<div class="command-line">
  <BackLink to="/settings" label="Settings" />
  <PageHeader title="Command line" />
  <Approval />
  <Sessions />
</div>

<style>
  .command-line {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    max-inline-size: var(--content-form);
  }

  .command-line > :global(a) {
    align-self: start;
    margin-block-end: calc(var(--space-4) * -1);
    margin-inline-start: calc(var(--space-2) * -1);
  }
</style>
