<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';

  /** Add a route, in the toolbar of Hosting > Routes and in its empty list (mockup routes, Frame 1). */
  const { onadd }: { onadd: () => void } = $props();
</script>

<FormButton data-add-route tone="primary" icon="carbon:add" onclick={onadd}>Add a route</FormButton>
