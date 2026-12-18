<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { read, write } from '../runtime/preferences';

  const origin = useHub().address.origin;
  let enabled = $state(read(origin, '.provider') === 'on' || read(origin, '.vault') === 'yes');
  let notice = $state('');

  function toggle(): void {
    if (enabled && read(origin, '.vault') === 'yes') {
      notice = 'Remove your saved key in VPN Orders first.';
      return;
    }
    const next = enabled ? 'off' : 'on';
    write(origin, '.provider', next);
    if (read(origin, '.provider') !== next) {
      notice = 'Could not save the provider preference on this device.';
      return;
    }
    enabled = read(origin, '.provider') === 'on';
    notice = enabled ? 'Open VPN Locations to choose a server.' : 'Existing orders remain in VPN Orders.';
  }
</script>

<FormButton size="sm" aria-pressed={enabled} onclick={toggle}>{enabled ? 'Disable' : 'Enable'}</FormButton>
{#if notice}<small role="status">{notice}</small>{/if}
