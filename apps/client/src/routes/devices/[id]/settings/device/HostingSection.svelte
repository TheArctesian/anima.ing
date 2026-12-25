<script lang="ts">
  import { ManageApplications } from '$lib/desktop/applications/manage.svelte';
  import type { ThisComputerShell } from '$lib/desktop/daemon/shell';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import SettingsSection from '$lib/settings/SettingsSection.svelte';
  import { SECTIONS } from '../sections';

  interface Props {
    host: string;
    os: string;
    /** `null` outside the desktop app. */
    shell: ThisComputerShell | null;
  }

  const { host, os, shell }: Props = $props();

  // The device and the shell are fixed for the life of the tab.
  // svelte-ignore state_referenced_locally
  const manage = new ManageApplications(shell, { host, os });
  const known = $derived(manage.state === 'on' || manage.state === 'off');

  $effect(() => {
    void manage.check();
    return () => {
      manage.dispose();
    };
  });
</script>

{#snippet hint()}
  {#if manage.state === null}
    <p class="hint">Set at the machine itself: in the Anima app there, or with <code>anima-daemon applications on</code>. On Anima OS: <code>sudo anima-enable-hosting --enable</code>.</p>
  {:else if manage.state === 'no-daemon'}
    <p class="hint">Install the daemon on this computer first, in Monitoring.</p>
  {:else if manage.state === 'old-daemon'}
    <p class="hint">The daemon on this computer is older than the app. Restart the app to update it.</p>
  {:else}
    <p class="hint">The hub can install and change applications on this computer. Setup enables hosting by default and asks for your password to install missing software. On Bazzite, restart after Docker is staged. Turning hosting off keeps applications running.</p>
  {/if}
{/snippet}
{#snippet message()}<p role="alert">{manage.message}</p>{/snippet}

<SettingsSection {...SECTIONS.hosting}>
  <SettingRow label="Manage applications" {hint} message={manage.message === null ? undefined : message}>
    {#if manage.state !== null}
      <!-- The switch moves only when the daemon answers, so it never shows a state that the machine does not have. -->
      <Switch
        label="Manage applications"
        checked={manage.state === 'on'}
        disabled={!known || manage.busy}
        onchange={(next) => {
          void manage.turn(next);
          return false;
        }}
      />
    {/if}
  </SettingRow>
</SettingsSection>
