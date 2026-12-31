<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  import { parseDeviceId } from '../device-id';
  import DetailBody from './DetailBody.svelte';

  const page = usePage();
  const id = $derived(parseDeviceId(page.params.id ?? ''));
</script>

{#if id}<DetailBody {id} />{/if}
