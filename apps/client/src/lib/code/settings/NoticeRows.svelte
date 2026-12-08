<script lang="ts">
  import { CODE_NOTICE_EVENTS, saveNotices, storedNotices, type CodeNoticeEvent, type NoticePreferences } from '$lib/agent-threads/live/notices/preferences';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';

  let settings = $state(storedNotices());
  let problem = $state('');

  function change(part: Partial<NoticePreferences>): boolean {
    const next = { ...settings, ...part };
    if (next.quiet && (next.start === next.end || next.start === '' || next.end === '')) {
      problem = 'Choose different start and end times.';
      return false;
    }
    try {
      saveNotices(localStorage, next);
      settings = next;
      problem = '';
      return true;
    } catch {
      problem = 'Could not save Code notification settings on this device.';
      return false;
    }
  }

  function eventEnabled(event: CodeNoticeEvent, enabled: boolean): boolean {
    const events = settings.events.filter((item) => item !== event);
    if (enabled) events.push(event);
    return change({ events });
  }
</script>

<SettingRow label="Desktop alerts" for="code-notices-enabled">
  <Switch id="code-notices-enabled" label="Desktop alerts" checked={settings.enabled} onchange={(enabled) => change({ enabled })} />
</SettingRow>

{#each CODE_NOTICE_EVENTS as event (event.id)}
  <SettingRow label={event.label} for={`code-notices-${event.id}`}>
    <Switch id={`code-notices-${event.id}`} label={event.label} checked={settings.events.includes(event.id)}
      disabled={!settings.enabled} onchange={(enabled) => eventEnabled(event.id, enabled)} />
  </SettingRow>
{/each}

<SettingRow label="Quiet hours" for="code-notices-quiet">
  {#snippet hint()}<p class="hint">Pause all Code alerts during these hours in this device’s local time.</p>{/snippet}
  <Switch id="code-notices-quiet" label="Quiet hours" checked={settings.quiet}
    disabled={!settings.enabled} onchange={(quiet) => change({ quiet })} />
</SettingRow>

{#if settings.quiet}
  <SettingRow label="Quiet hours start" for="code-notices-start">
    <input id="code-notices-start" type="time" value={settings.start} disabled={!settings.enabled}
      onchange={(event) => change({ start: event.currentTarget.value })} />
  </SettingRow>
  <SettingRow label="Quiet hours end" for="code-notices-end">
    <input id="code-notices-end" type="time" value={settings.end} disabled={!settings.enabled}
      onchange={(event) => change({ end: event.currentTarget.value })} />
  </SettingRow>
{/if}

{#if problem !== ''}<p role="alert">{problem}</p>{/if}
