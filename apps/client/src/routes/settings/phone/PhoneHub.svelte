<script lang="ts">
  import { accessApi } from '$lib/access/api';
  import { TOKEN_UNREADABLE } from '$lib/hub/hub';
  import { useHub } from '$lib/hub/context';

  // The Hub row of the phone layout (mockup 7): a dot for whether the hub answers, and the hub. The API has no hub name,
  // so the row shows the address. The Link and This device rows wait for the link on a phone (mobile plan M3-1).
  const hub = useHub();
  const api = accessApi(hub);
  let status = $state<'Checking…' | 'Reachable' | 'Unreachable' | 'Unknown'>('Checking…');
  const host = $derived(new URL(hub.address.origin).host);

  $effect(() => {
    void api.me().then((result) => {
      // A local token failure or an ambiguous gateway reply cannot establish reachability.
      if (result.ok) status = 'Reachable';
      else if (result.error.code === 'unreachable') status = 'Unreachable';
      else if (result.error === TOKEN_UNREADABLE || result.error.code === 'malformed' || result.error.code === 'UNAVAILABLE') status = 'Unknown';
      else status = 'Reachable';
    });
  });
</script>

<div class="phone-kv hub-row">
  <span>Hub</span>
  <span class="v hub-answer">
    <span>{#each host.split('.') as label, i (i)}{#if i > 0}.<wbr />{/if}{label}{/each}</span>
    <span role="status" aria-label="Hub status">
      <span class="dot" class:up={status === 'Reachable'} class:down={status === 'Unreachable'} aria-hidden="true"></span>
      {status}
    </span>
  </span>
</div>
