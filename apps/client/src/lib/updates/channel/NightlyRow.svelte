<script lang="ts">
  import { RELEASES_BASE } from '$lib/builds/upload';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import { isMac } from '$lib/platform/mac';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { readInstalledChannel } from '../desktop.svelte';
  import { isLocalBuild } from '../local-build';

  const NIGHTLY_RELEASES = 'https://nightly-releases.anima.ing';
  const hintId = $props.id();
  let nightly = $state<boolean>();
  let open = $state(false);
  let opening = $state(false);
  let failed = $state(false);
  const target = $derived(nightly ? 'Stable' : 'Nightly');
  const appName = $derived(nightly ? 'Anima.ing' : 'Anima.ing Nightly');
  const mac = $derived(isMac(navigator.userAgent));
  const linux = $derived(/\bLinux x86_64\b/.test(navigator.userAgent));

  $effect(() => {
    if (isLocalBuild() || import.meta.env.DEV || (!mac && !linux)) return;
    void readInstalledChannel().then((channel) => {
      if (channel !== null) nightly = channel === 'nightly';
    }).catch(() => {
      console.warn('The installed update channel could not be read.');
    });
  });

  function showInstall(): false {
    failed = false;
    open = true;
    return false;
  }

  async function download(): Promise<void> {
    const base = nightly ? RELEASES_BASE : NIGHTLY_RELEASES;
    const file = mac ? 'Anima.dmg' : 'Anima-x86_64.AppImage';
    opening = true;
    failed = false;
    try {
      await webViewShell().openSystemBrowser(`${base}/${file}`);
    } catch {
      failed = true;
    } finally {
      opening = false;
    }
  }
</script>

{#if nightly !== undefined}
  <SettingRow label="Nightly updates" for={hintId + '-switch'}>
    {#snippet hint()}
      <p class="hint" id={hintId}>This app receives {nightly ? 'nightly' : 'stable'} updates. Switching opens instructions for the other app.</p>
    {/snippet}
    <Switch id={hintId + '-switch'} label="Nightly updates" describedby={hintId} checked={nightly} onchange={showInstall} />
  </SettingRow>

  <Modal {open} title={`Switch to ${target.toLowerCase()} updates`} onClose={() => { open = false; }} preset="sm">
    {#if mac}
      <p>If you need to install {appName}, open the downloaded disk image and copy the app to Applications alongside your other Anima app.</p>
    {:else}
      <p>If you need to install {appName}, save the download as {nightly ? 'Anima-Stable.AppImage' : 'Anima-Nightly.AppImage'} alongside your other Anima AppImage and make it executable.</p>
    {/if}
    <p>Save your work and quit this app before opening {appName}. Use the same hub to access your devices and projects. You may need to sign in again.</p>
    {#if failed}<p role="alert">Could not open the download in your browser. Try again.</p>{/if}
    {#snippet footer()}
      <FormButton data-autofocus onclick={() => { open = false; }}>Close</FormButton>
      <FormButton tone="primary" busy={opening} onclick={download}>Download {target}</FormButton>
    {/snippet}
  </Modal>
{/if}

<style>
  p {
    margin: 0;
  }

  p + p {
    margin-block-start: var(--space-3);
  }
</style>
