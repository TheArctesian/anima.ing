<script lang="ts">
  import { pageTitle } from '$lib/page/title';
  import Library from '$lib/library/Library.svelte';
</script>

<svelte:head><title>{pageTitle('Library')}</title></svelte:head>

<Library />
