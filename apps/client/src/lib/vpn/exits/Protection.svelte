<script lang="ts">
  import { settings } from './reconnect';
  import Input from '$lib/forms/input/Input.svelte';
  let { profiles, save, locked }: {
    profiles: Record<string, string>;
    save: (value: Record<string, string>) => void;
    locked: boolean;
  } = $props();
  const options = $derived(settings(profiles));
  const switches = [
    { key: 'killSwitch', name: 'Kill switch', detail: 'Block tunneled traffic on peer loss while the adapter runs. Quitting the app releases the routes.' },
    { key: 'autoReconnect', name: 'Auto-reconnect', detail: 'Retry the same node while signed in.' },
    { key: 'publicIp', name: 'Show public IP', detail: 'Check the exit address through ipify on connection.' },
  ] as const;
</script>

<fieldset disabled={locked}>
  <legend>VPN settings</legend>
  {#if locked}<small>Disconnect to change routing settings.</small>{/if}
  {#each switches as item (item.key)}
    <label>
      <input type="checkbox" checked={options[item.key]}
        onchange={(event) => save({ ...profiles, [item.key]: event.currentTarget.checked ? 'on' : 'off' })} />
      {item.name}
      <small>{item.detail}</small>
    </label>
  {/each}
  <label>Split tunneling
    <Input aria-label="Bypass destinations" placeholder="192.168.1.0/24, 10.0.0.8" value={profiles.bypass ?? ''}
      oninput={(event) => save({ ...profiles, bypass: event.currentTarget.value })} />
    <small>These IPs or CIDR ranges use your normal network even when blocked. DNS stays in the tunnel.</small>
  </label>
</fieldset>

<style>
  fieldset { margin: 0; padding: 0; border: 0; min-inline-size: 0; }
  legend { font-weight: var(--weight-medium); }
  label { display: block; margin-block: var(--space-3); font-size: var(--text-sm); }
  small { display: block; margin-top: var(--space-1); color: var(--text-secondary); }
</style>
