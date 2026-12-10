<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import type { BotEventKind } from '$lib/hub/generated/graphql';
  import { eventWords, WEEKDAYS } from '../words';
  import type { BotDraft } from './form';

  interface Props {
    draft: BotDraft;
    error?: string | undefined;
  }

  const { draft = $bindable(), error }: Props = $props();
  const EVENTS: readonly BotEventKind[] = ['MENTION', 'LABEL', 'FAILED_WORKFLOW_RUN'];
  const handle = $derived(`@anima-${draft.name === '' ? '<name>' : draft.name}`);

  function toggle<T>(list: T[], value: T, on: boolean): T[] {
    return on ? [...list.filter((each) => each !== value), value] : list.filter((each) => each !== value);
  }
</script>

<!-- The triggers of a bot (THR-266, THR-267): a schedule, events of GitHub, or both. -->
<fieldset class="triggers">
  <legend>Starts on</legend>
  <Field label="Schedule" {error}>
    {#snippet children(link)}
      <Select {...link} bind:value={draft.mode}>
        <option value="none">No schedule</option>
        <option value="time">At a time on days of the week</option>
        <option value="every">Every few hours</option>
      </Select>
    {/snippet}
  </Field>
  {#if draft.mode === 'time'}
    <div class="row">
      <Field label="Time (24 hours)">{#snippet children(link)}<Input {...link} bind:value={draft.time} mono placeholder="09:00" />{/snippet}</Field>
      <Field label="Time zone">{#snippet children(link)}<Input {...link} bind:value={draft.timeZone} />{/snippet}</Field>
    </div>
    <div class="days" role="group" aria-label="Days">
      {#each WEEKDAYS as day (day)}
        <label><input type="checkbox" checked={draft.days.includes(day)} onchange={(event) => (draft.days = toggle(draft.days, day, event.currentTarget.checked))} />{day.slice(0, 1)}{day.slice(1, 3).toLowerCase()}</label>
      {/each}
    </div>
  {:else if draft.mode === 'every'}
    <div class="row">
      <Field label="Every (hours)" constraint="1 to 168, counted from midnight of a Monday.">{#snippet children(link)}<Input {...link} type="number" min="1" max="168" bind:value={draft.everyHours} />{/snippet}</Field>
      <Field label="Time zone">{#snippet children(link)}<Input {...link} bind:value={draft.timeZone} />{/snippet}</Field>
    </div>
  {/if}
  <div class="events" role="group" aria-label="Events of GitHub">
    {#each EVENTS as kind (kind)}
      <label><input type="checkbox" checked={draft.events.includes(kind)} onchange={(event) => (draft.events = toggle(draft.events, kind, event.currentTarget.checked))} />{eventWords(kind, handle)}</label>
    {/each}
    <p class="quiet">A mention or a label starts a run only for an account of "Who may ask". The hub reads GitHub each 60 seconds.</p>
  </div>
</fieldset>

<style>
  .triggers {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0 0 var(--space-2);
    font-weight: var(--weight-medium);
  }

  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }

  .days,
  .events {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }

  .events {
    flex-direction: column;
  }

  label {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
  }

  input[type='checkbox'] {
    accent-color: var(--accent);
  }

  .quiet {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }
</style>
