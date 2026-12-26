<script lang="ts">
  import Versions from '$lib/updates/compatibility/Versions.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import ConfirmModal from '$lib/forms/modal/ConfirmModal.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { needsNewerHub, type HubError, type HubResult } from '$lib/hub/hub';
  import type { IconName } from '$lib/icons/icons';
  import { createClock } from '$lib/nav/clock.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import SettingsSection from '$lib/settings/SettingsSection.svelte';
  import { linkApi, type LinkApi, type LinkDevice, type LinkRelay } from './api';
  import DeviceRow from './DeviceRow.svelte';
  import { devicesShown } from './devices';
  import InviteMaker from './InviteMaker.svelte';
  import RelayRows from './relay/RelayRows.svelte';

  interface Props {
    section: { id: string; title: string; icon: IconName; description: string };
    onVisibility?: (shown: boolean) => void;
    /** Called with true once the hub answered the list, so the page knows if this section shows. */
    onSettled?: (settled: boolean) => void;
    clock?: { readonly current: Date };
    api?: LinkApi;
    /** Whether Anima.ing hosts the hub. */
    hosted?: boolean;
  }

  const hub = useHub();
  const { section, onVisibility = () => undefined, onSettled = () => undefined, clock = createClock(1000), api = linkApi(hub), hosted = hubIsHosted(hub.address.origin) }: Props = $props();
  let devices = $state<readonly LinkDevice[]>([]);
  let answer = $state<{ ok: true } | { ok: false; error: HubError } | null>(null);
  let inviting = $state(false);
  let revoking = $state<LinkDevice | null>(null);
  let relay = $state<LinkRelay | null>(null);
  let relayFailed = $state(false);
  const shown = $derived(devicesShown(answer));

  $effect(() => onVisibility(shown === 'listed' || shown === 'failed'));
  $effect(() => onSettled(answer !== null));

  async function load(): Promise<void> {
    const result = await api.devices();
    if (result.ok) devices = result.value;
    answer = result.ok ? { ok: true } : { ok: false, error: result.error };
  }

  // No relay rows for a hub that is older than the read, or that has no link (UNAVAILABLE hides the section).
  async function loadRelay(): Promise<void> {
    const result = await api.relay();
    relay = result.ok ? result.value : null;
    relayFailed = !result.ok && !needsNewerHub(result.error) && result.error.code !== 'UNAVAILABLE';
  }

  $effect(() => {
    void load();
    void loadRelay();
  });

  async function revoke(): Promise<HubResult<unknown>> {
    if (revoking === null) return { ok: true, value: undefined };
    const result = await api.revoke(revoking.key);
    if (result.ok) {
      revoking = null;
      await load();
    }
    return result;
  }
</script>

<!-- Hidden on a hub with no link (the VPS mode answers UNAVAILABLE) (FRN-009). -->
{#if shown === 'listed' || shown === 'failed'}
  <SettingsSection {...section}>
    {#if relay !== null}
      <RelayRows link={relay} {devices} {hosted} />
    {:else if relayFailed}
      <div class="list">
        <p role="alert">Can't load the link's relay.</p>
        <FormButton size="sm" onclick={() => void loadRelay()}>Retry</FormButton>
      </div>
    {/if}
    <SettingRow label="New device">
      {#snippet hint()}<p class="hint">Works once. Expires after 15 minutes.</p>{/snippet}
      <FormButton tabindex={0} onclick={() => (inviting = true)}>Invite device</FormButton>
    </SettingRow>
    <div class="list">
      {#if shown === 'failed'}
        {#if answer && !answer.ok && needsNewerHub(answer.error)}
          <p role="alert">The hub answered but does not support the device list request.</p>
          <Versions />
        {:else}
          <p role="alert">Could not load the device list. Check the connection in Settings → Hub, then retry.</p>
        {/if}
        <FormButton size="sm" onclick={() => void load()}>Retry</FormButton>
      {:else if devices.length === 0}
        <p class="quiet">No devices yet.</p>
      {:else}
        <ul>
          {#each devices as device (device.key)}
            <DeviceRow {device} onrevoke={() => (revoking = device)} />
          {/each}
        </ul>
      {/if}
    </div>
  </SettingsSection>
{/if}

{#if inviting}
  <Modal open title="Invite device" preset="md" solid reflow size="guide" closeOnScrim={false} dismissible onClose={() => { inviting = false; void load(); }}>
    <InviteMaker {api} now={clock.current} />
  </Modal>
{/if}

{#key revoking?.key}
  <ConfirmModal
    open={revoking !== null}
    title="Revoke {revoking?.name ?? ''}?"
    body="Its link and open sessions end now. Rejoining needs a new invite."
    confirmLabel="Revoke {revoking?.name ?? ''}"
    onConfirm={revoke}
    onCancel={() => (revoking = null)}
  />
{/key}

<style>
  .list {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-1);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  ul {
    display: grid;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  .quiet {
    color: var(--text-secondary);
  }
</style>
