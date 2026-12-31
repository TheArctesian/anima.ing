<script lang="ts">
  import ExitBrowser from '$lib/vpn/exits/ExitBrowser.svelte';
  import { preferences, write, type Preferences } from '$lib/vpn/runtime/preferences';
  import { node, origin, rejectAction, release, seed } from './synthetic';

  const { variant }: { variant: string } = $props();
  let profiles = $state.raw<Preferences>({});
  function initialize() {
    seed(variant);
    profiles = preferences(origin);
  }
  function save(next: Preferences) {
    write(origin, '.profiles', JSON.stringify(next));
    profiles = preferences(origin);
  }
  initialize();
</script>

<ExitBrowser nodesReady nodes={[node]} {profiles} {save} active="" activeName="" held={false}
  locked={variant === 'locked'} ordering={false} connect={rejectAction} created={rejectAction} enroll={rejectAction}>
  {#snippet header()}<strong>Profiles fixture</strong>{/snippet}
  {#snippet traffic()}
    {#if variant === 'paused'}<button onclick={release}>Release sample</button>{/if}
  {/snippet}
</ExitBrowser>
