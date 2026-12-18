<script lang="ts">
  import { untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useActionFeedback } from '$lib/forms/feedback/feedback.svelte';
  import SaveMark from '$lib/forms/feedback/SaveMark.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import type { UpdateAutomatically, UpdateSetting, UpdateWindowInput } from '../api';
  import { DAYS, fieldsOf, inputOf, problemOf, sameFields, type Day, type WindowFields } from './window';

  interface Props {
    setting: UpdateSetting;
    save: (automatically: UpdateAutomatically, window: UpdateWindowInput | null) => Promise<HubResult<UpdateSetting>>;
  }

  const { setting, save }: Props = $props();
  const id = $props.id();
  const OPTIONS = [
    { value: 'OFF', label: 'Off' },
    { value: 'MACHINES', label: 'Machines' },
    { value: 'MACHINES_AND_HUB', label: 'Machines and hub' },
  ] as const;
  const WHEN = [
    { value: 'any', label: 'Any time' },
    { value: 'window', label: 'In a window' },
  ] as const;

  const saved = $derived(fieldsOf(setting.window));
  let draft = $state<WindowFields>(fieldsOf(null));
  let choice = $state<UpdateAutomatically>('MACHINES_AND_HUB');
  let choiceFailed = $state(false);
  let windowFailed = $state(false);
  let working = $state(false);
  const choiceMark = useActionFeedback();
  const windowMark = useActionFeedback();
  const problem = $derived(problemOf(draft));
  const changed = $derived(!sameFields(draft, saved));

  // What the hub holds replaces the draft when it differs from the last answer, never on a reload that changed nothing.
  const held = $derived(JSON.stringify(setting));
  $effect(() => {
    void held;
    draft = untrack(() => saved);
    choice = untrack(() => setting.automatically);
  });

  async function choose(next: UpdateAutomatically): Promise<void> {
    choiceFailed = false;
    const result = await choiceMark.track(save(next, inputOf(saved)), (outcome) => outcome.ok);
    if (!result.ok) {
      choice = setting.automatically;
      choiceFailed = true;
    }
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (working || !changed || problem !== null) return;
    working = true;
    windowFailed = false;
    try {
      const result = await windowMark.track(save(setting.automatically, inputOf(draft)), (outcome) => outcome.ok);
      windowFailed = !result.ok;
    } finally {
      working = false;
    }
  }

  const toggle = (day: Day): void => {
    draft = { ...draft, days: draft.days.includes(day) ? draft.days.filter((each) => each !== day) : [...draft.days, day] };
  };
  const choiceState = $derived(choiceFailed ? 'refused' : choiceMark.state === 'pending' ? 'saving' : choiceMark.state === 'done' ? 'saved' : undefined);
</script>

<SettingRow label="Update automatically">
  {#snippet status()}<SaveMark mark={choiceState} />{/snippet}
  {#snippet hint()}
    <p class="hint">"Machines and hub" also updates the hub when that is built. Today it updates the machines.</p>
  {/snippet}
  <Segmented label="Update automatically" options={OPTIONS} bind:value={choice} onchange={choose} />
</SettingRow>

<form novalidate onsubmit={submit} aria-label="Window of automatic updates">
  <SettingRow label="Window">
    {#snippet status()}<SaveMark mark={windowFailed ? 'refused' : windowMark.state === 'pending' ? 'saving' : windowMark.state === 'done' ? 'saved' : undefined} />{/snippet}
    {#snippet hint()}<p class="hint">An automatic rollout starts a step only in the window.</p>{/snippet}
    <Segmented
      label="When automatic updates may start"
      options={WHEN}
      value={draft.anyTime ? 'any' : 'window'}
      onchange={(next) => { draft = { ...draft, anyTime: next === 'any' }; }}
    />
  </SettingRow>
  {#if !draft.anyTime}
    <div class="fields">
      <fieldset>
        <legend>Days</legend>
        {#each DAYS as { day, label } (day)}
          <label class="day"><input type="checkbox" checked={draft.days.includes(day)} onchange={() => { toggle(day); }} />{label}</label>
        {/each}
      </fieldset>
      <label>Start <input type="time" value={draft.start} oninput={(event) => { draft = { ...draft, start: event.currentTarget.value }; }} /></label>
      <label>Hours <input type="number" min="1" max="24" step="1" value={draft.hours} oninput={(event) => { draft = { ...draft, hours: event.currentTarget.valueAsNumber }; }} /></label>
      <label>Time zone <input type="text" class="zone" value={draft.timeZone} autocomplete="off" spellcheck="false" oninput={(event) => { draft = { ...draft, timeZone: event.currentTarget.value }; }} /></label>
    </div>
  {/if}
  <div class="footer">
    <p class="problem" id="{id}-problem" role="alert">{windowFailed ? 'Could not save the window.' : (changed ? (problem ?? '') : '')}</p>
    <FormButton type="submit" tone="primary" aria-disabled={!changed || problem !== null || working}>Save changes</FormButton>
  </div>
</form>

<style>
  .fields {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-3) var(--space-4);
    padding: var(--space-2) var(--space-1) var(--space-3);
    font-size: var(--text-sm);
  }

  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2) var(--space-3);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0;
    color: var(--text-secondary);
  }

  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-secondary);
  }

  .day {
    flex-direction: row;
    align-items: center;
    color: var(--text);
  }

  input[type='time'],
  input[type='number'],
  .zone {
    box-sizing: border-box;
    block-size: var(--space-8);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background-color: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-md);
  }

  input[type='number'] {
    inline-size: calc(var(--space-8) * 2);
  }

  input:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-1);
  }

  .problem {
    margin: 0;
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }
</style>
