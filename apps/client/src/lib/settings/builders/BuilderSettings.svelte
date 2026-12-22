<script lang="ts">
  import Switch from '$lib/forms/switch/Switch.svelte';
  import { useHub } from '$lib/hub/context';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { changeBuilders, readBuilders } from './api';

  const hub = useHub();
  let policy = $state<Awaited<ReturnType<typeof readBuilders>>>(null);
  let busy = $state(false);
  let problem = $state('');

  async function refresh(update?: { enabled: boolean; id: string | null }): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    try {
      if (update && !(await changeBuilders(hub, update.enabled, update.id))) {
        problem = 'Could not save. Check your connection and try again.';
      }
      policy = await readBuilders(hub);
      if (!policy) problem = 'Builder settings are unavailable. Check your connection and hub version.';
    } catch {
      policy = null;
      problem = 'Could not reach the hub. Try again.';
    } finally {
      busy = false;
    }
  }

  function save(enabled: boolean, id: string | null): false {
    void refresh({ enabled, id });
    return false;
  }
</script>

<SettingRow label="Mac test builders">
  {#snippet hint()}<p class="hint">Use eligible Macs for isolated tests, including Macs you add later. GitHub handles tests when no Mac is ready. This grants no signing access.</p>{/snippet}
  {#if policy}
    <Switch label="Mac test builders" checked={policy.enabled} disabled={busy} onchange={(next) => save(next, null)} />
  {:else}
    <button type="button" disabled={busy} onclick={() => void refresh()}>{busy ? 'Loading…' : 'Manage'}</button>
  {/if}
  {#snippet message()}
    {#if problem}<p role="alert">{problem}</p>{/if}
  {/snippet}
</SettingRow>
{#if policy?.enabled}
  {#each policy.machines as mac (mac.id)}
    <SettingRow label={mac.name}>
      {#snippet hint()}<p class="hint">{mac.included ? mac.reason : 'Excluded from tests'}</p>{/snippet}
      <Switch label={`Include ${mac.name} in tests`} checked={mac.included} disabled={busy} onchange={(next) => save(next, mac.id)} />
    </SettingRow>
  {:else}
    <p class="hint">No compatible Macs have reported in yet.</p>
  {/each}
{/if}
