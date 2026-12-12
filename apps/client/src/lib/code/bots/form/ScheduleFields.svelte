<script lang="ts">
  import type { BotWeekday } from '$lib/hub/generated/graphql';
  import { WEEKDAYS } from '../words';
  import type { BotDraft } from './form';

  interface Props {
    draft: BotDraft;
    phone?: boolean;
    error?: string | undefined;
  }

  const { draft = $bindable(), phone = false, error }: Props = $props();
  const id = $props.id();

  function toggleDay(day: BotWeekday): void {
    draft.days = draft.days.includes(day) ? draft.days.filter((each) => each !== day) : [...draft.days, day];
  }
</script>

<!-- The schedule of a bot (THR-266), under the toggle "On a schedule…": a time on days of the week, or every few hours, in a time zone. -->
<div class="schedule" role="group" aria-label="Schedule" aria-describedby={error === undefined ? undefined : `${id}-error`}>
  <div class="kind" role="radiogroup" aria-label="How often">
    <button type="button" role="radio" aria-checked={draft.mode !== 'every'} onclick={() => (draft.mode = 'time')}>At a time</button>
    <button type="button" role="radio" aria-checked={draft.mode === 'every'} onclick={() => (draft.mode = 'every')}>Every few hours</button>
  </div>
  <div class="row">
    {#if draft.mode === 'every'}
      <label class="field">Every <input class="hours" type="number" min="1" max="168" bind:value={draft.everyHours} /> hours</label>
    {:else}
      <label class="field">{phone ? 'Time' : 'At'} <input class="time" type="time" bind:value={draft.time} /></label>
      <span class="days" role="group" aria-label="Days">
        {#each WEEKDAYS as day (day)}
          <button type="button" class="day" aria-pressed={draft.days.includes(day)} aria-label={day.toLowerCase()} onclick={() => toggleDay(day)}>{day.slice(0, 1)}{phone ? day.slice(1, 3).toLowerCase() : ''}</button>
        {/each}
      </span>
    {/if}
    <label class="field zone">{phone ? 'Time zone' : 'in'} <input type="text" aria-label="Time zone" spellcheck="false" bind:value={draft.timeZone} /></label>
  </div>
  {#if draft.mode === 'every'}<p class="quiet">Counted from midnight of a Monday, 1 to 168 hours.</p>{/if}
  {#if error !== undefined}<p class="error" id="{id}-error" role="alert">{error}</p>{/if}
</div>

<style>
  .schedule {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    font-size: var(--code-text-small);
  }

  .kind {
    display: inline-flex;
    align-self: flex-start;
    padding: var(--border-focus);
    border-radius: var(--radius-md);
    background: var(--surface-base);
  }

  .kind button {
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-3);
    border: 0;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--code-quiet-text);
    font: inherit;
    cursor: pointer;
  }

  .kind button[aria-checked='true'] {
    background: var(--surface-raised);
    box-shadow: var(--elevation-1);
    color: var(--text);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    align-items: center;
  }

  .field {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    color: var(--code-quiet-text);
  }

  input {
    box-sizing: border-box;
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
  }

  input:focus-visible,
  .kind button:focus-visible,
  .day:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .hours {
    inline-size: calc(var(--space-16) * 1.1);
  }

  .time {
    font-variant-numeric: tabular-nums;
  }

  .zone input {
    inline-size: calc(var(--space-16) * 2.25);
  }

  .days {
    display: inline-flex;
    gap: var(--space-1);
  }

  .day {
    inline-size: var(--code-control-dense);
    block-size: var(--code-control-dense);
    padding: 0;
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-pill);
    background: var(--surface-base);
    color: var(--code-quiet-text);
    font: inherit;
    font-size: var(--code-text-meta);
    cursor: pointer;
  }

  .day[aria-pressed='true'] {
    border-color: var(--accent);
    background: var(--accent-tint);
    color: var(--text);
  }

  .quiet,
  .error {
    margin: 0;
    font-size: var(--code-text-meta);
  }

  .quiet {
    color: var(--code-quiet-text);
  }

  .error {
    color: var(--status-down-text);
  }
</style>
