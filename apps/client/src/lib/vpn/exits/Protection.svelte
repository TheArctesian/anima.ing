<script lang="ts">
  import { settings } from './reconnect';
  import { changeExit } from '$lib/desktop/link/exit';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  let { profiles, save, locked }: {
    profiles: Record<string, string>;
    save: (value: Record<string, string>) => void;
    locked: boolean;
  } = $props();
  let result = $state('');
  async function diagnose(): Promise<void> {
    try {
      result = (await changeExit('diagnostics')).value;
    } catch { result = 'Could not reach the routing service.'; }
  }
  const options = $derived({
    ...settings(profiles), startup: profiles.startup === 'on', wifi: profiles.wifi === 'on',
    failover: profiles.failover === 'on', notifications: profiles.notifications === 'on',
  });
  const switches = [
    { key: 'killSwitch', name: 'Kill switch', detail: 'Block tunneled traffic on peer loss while the adapter runs. If the app quits, routes stay blocked until you reconnect or disconnect.' },
    { key: 'autoReconnect', name: 'Auto-reconnect', detail: 'Retry the same node while signed in.' },
    { key: 'startup', name: 'Connect on app startup', detail: 'Quick Connect when this hub opens.' },
    { key: 'wifi', name: 'Protect unfamiliar Wi-Fi', detail: 'Connect when a new Wi-Fi name is visible to the OS.' },
    { key: 'failover', name: 'Trusted failover', detail: 'After repeated retries, use a backup marked in Profiles.' },
    { key: 'notifications', name: 'Connection notifications', detail: 'Show system alerts on status changes.' },
    { key: 'publicIp', name: 'Show public IP', detail: 'Check the exit address through ipify on connection.' },
  ] as const;
</script>

<label class="option">
  <input type="checkbox" name="stars" checked={profiles.stars !== 'off'}
    onchange={(event) => save({ ...profiles, stars: event.currentTarget.checked ? 'on' : 'off' })} />
  Starry globe background
</label>
<fieldset disabled={locked}>
  <legend>VPN settings</legend>
  {#if locked}<small>Disconnect to change routing settings.</small>{/if}
  {#each switches as item (item.key)}
    <label class="option">
      <input type="checkbox" checked={options[item.key]}
        onchange={(event) => save({ ...profiles, [item.key]: event.currentTarget.checked ? 'on' : 'off' })} />
      {item.name}
      <small>{item.detail}</small>
    </label>
  {/each}
  <label>Trusted Wi-Fi names
    <Input aria-label="Trusted Wi-Fi names" placeholder="Home, Office" value={profiles.trustedWifi ?? ''}
      oninput={(event) => save({ ...profiles, trustedWifi: event.currentTarget.value })} />
    <small>Names can be spoofed. Hidden networks cannot trigger this rule.</small>
  </label>
  <label>DNS through exit
    <Input aria-label="DNS through exit" placeholder="1.1.1.1" value={profiles.dns ?? ''}
      oninput={(event) => save({ ...profiles, dns: event.currentTarget.value })} />
    <small>Public DNS server IP with TCP support</small>
  </label>
  <label>Bypass applications
    <Input aria-label="Bypass applications" placeholder="Safari, Firefox" value={profiles.apps ?? ''}
      oninput={(event) => save({ ...profiles, apps: event.currentTarget.value })} />
    <small>Exact process names, separated by commas. Matching processes use the normal network even when blocked.</small>
  </label>
  <label>Split tunneling
    <Input aria-label="Bypass destinations" placeholder="192.168.1.0/24, 10.0.0.8" value={profiles.bypass ?? ''}
      oninput={(event) => save({ ...profiles, bypass: event.currentTarget.value })} />
    <small>These IPs or CIDR ranges use your normal network even when blocked. DNS stays in the tunnel.</small>
  </label>
</fieldset>
<FormButton onclick={() => void diagnose()}>Check routing</FormButton>
{#if result}<small role="status">{result}</small>{/if}

<style>
  fieldset { margin: 0; padding: 0; border: 0; min-inline-size: 0; }
  legend { padding: 0; font-size: var(--text-lg); font-weight: var(--weight-medium); }
  .option { display: grid; grid-template-columns: var(--icon-sm) minmax(0, 1fr); column-gap: var(--space-2); align-items: center; }
  .option input { margin: 0; }
  .option small { grid-column: 2; font-size: var(--text-xs); }
  .option:first-child { margin-top: 0; }
  label { display: block; margin-block: var(--space-3); font-size: var(--text-sm); }
  small { display: block; margin-top: var(--space-1); color: var(--text-secondary); }
</style>
