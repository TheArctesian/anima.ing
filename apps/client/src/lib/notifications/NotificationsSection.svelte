<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import type { HubResult } from '$lib/hub/hub';
  import type { LoadingClock } from '$lib/motion/loading/loading';
  import { notificationsApi, type NotificationSettings, type NotificationSettingsInput } from './api';
  import ChannelList from './channels/ChannelList.svelte';
  import SettingsForm from './settings/SettingsForm.svelte';
  import { D21_PLACEHOLDERS } from './template/template';

  // The channels and the settings load apart, so one failing leaves the other working (F-3).
  interface Props {
    clock?: LoadingClock;
    /** Called with true once the channels and the settings both have an answer. */
    onSettled?: (settled: boolean) => void;
  }

  const { clock, onSettled = () => undefined }: Props = $props();
  const api = notificationsApi(useHub());
  /** `null` while loading or after a failed load. */
  let settings = $state<NotificationSettings | null>(null);
  let settingsFailed = $state(false);
  let channelsSettled = $state(false);
  $effect(() => onSettled(channelsSettled && (settings !== null || settingsFailed)));

  async function loadSettings(): Promise<void> {
    const result = await api.settings();
    if (result.ok) {
      settings = result.value;
      settingsFailed = false;
    } else settingsFailed = true;
  }

  $effect(() => {
    void loadSettings();
    const refresh = () => { void loadSettings(); };
    window.addEventListener('anima-hub-settings-applied', refresh);
    return () => window.removeEventListener('anima-hub-settings-applied', refresh);
  });

  async function save(input: NotificationSettingsInput): Promise<HubResult<NotificationSettings>> {
    const result = await api.setSettings(input);
    if (result.ok) settings = result.value;
    return result;
  }
</script>

<ChannelList
  {api}
  defaultTemplate={settings?.template ?? { title: '', body: '' }}
  placeholders={settings?.placeholders ?? D21_PLACEHOLDERS}
  {clock}
  onSettled={(settled) => (channelsSettled = settled)}
/>
<!-- The number of channels is not known before the answer, so what is below the list waits for it out of sight (R-096, MOT-007). -->
<div class:held={!channelsSettled}>
<h3>Expiry and default template</h3>
<SettingsForm {settings} loadFailed={settingsFailed} onRetry={loadSettings} {save} />
</div>

<style>
  .held {
    visibility: hidden;
  }

  /* The heading's line is reserved from tokens, so a font load cannot move what is below it (MOT-007). */
  h3 {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border-block-start: var(--border-thin) solid var(--border-strong);
    min-block-size: calc(var(--text-md) * var(--leading-tight));
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }
</style>
