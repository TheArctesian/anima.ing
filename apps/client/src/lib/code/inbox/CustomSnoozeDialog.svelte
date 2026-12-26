<script lang="ts">
  import { tick } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import { customWake, localFields, type CustomSnooze } from './engine';

  interface Props {
    open: boolean;
    phone?: boolean;
    onPick: (until: Date) => void;
    onClose: () => void;
  }

  const { open, phone = false, onPick, onClose }: Props = $props();
  let mode = $state<CustomSnooze['mode']>('date');
  const formId = $props.id();
  const start = localFields(new Date(Date.now() + 3_600_000));
  let date = $state(start.date);
  let time = $state(start.time);
  let amount = $state('2');
  let unit = $state<'minutes' | 'hours' | 'days'>('hours');
  let invalid = $state<'date' | 'time' | 'amount' | null>(null);
  const scheduleError = 'Choose a valid date and time in the future.';

  const preview = $derived.by(() => {
    if (!phone || !open || invalid) return '';
    const wake = customWake(mode === 'date' ? { mode, date, time } : { mode, amount, unit }, new Date());
    if (!wake) return '';
    if (mode === 'duration') {
      const format = new Intl.NumberFormat(undefined, { style: 'unit', unit: unit.slice(0, -1) });
      return 'in ' + format.format(Number(amount));
    }
    return wake.toLocaleString(undefined, { weekday: 'short', month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' });
  });

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    const now = new Date();
    const wake = customWake(mode === 'date' ? { mode, date, time } : { mode, amount, unit }, now);
    if (wake === null) {
      invalid = mode === 'duration' ? 'amount' : !date || date < localFields(now).date ? 'date' : 'time';
      const form = event.currentTarget;
      if (form instanceof HTMLFormElement) {
        void tick().then(() => form.querySelector<HTMLInputElement>('input[aria-invalid="true"]')?.focus());
      }
      return;
    }
    invalid = null;
    onPick(wake);
  }
</script>

<!-- T3 Code's Custom snooze dialog: a date and a time, or a duration from now. -->
{#snippet actions()}
  <FormButton reflow={phone} onclick={onClose}>Cancel</FormButton>
  <FormButton reflow={phone} form={formId} tone="primary" type="submit">Snooze</FormButton>
{/snippet}

<Modal footer={phone ? actions : undefined} reflow={phone} solid={phone} {open} title="Custom snooze" {onClose} preset="sm">
  <form id={formId} class="custom" class:phone oninput={() => (invalid = null)} onsubmit={submit}>
    {#if !phone}<p class="lead">Choose when snoozed threads return to your inbox.</p>{/if}
    <Segmented
      reflow={phone}
      label="Schedule type"
      options={[
        { value: 'date', label: 'Date and time' },
        { value: 'duration', label: 'Duration' },
      ]}
      value={mode}
      onchange={(next) => {
        mode = next;
        invalid = null;
      }}
    />
    {#if mode === 'date'}
      <div class="pair">
        <Field label="Date" error={invalid === 'date' ? scheduleError : ''}>{#snippet children(link)}<Input type="date" min={localFields(new Date()).date} bind:value={date} {...link} />{/snippet}</Field>
        <Field label="Time" error={invalid === 'time' ? scheduleError : ''}>{#snippet children(link)}<Input type="time" bind:value={time} {...link} />{/snippet}</Field>
      </div>
    {:else}
      <div class="pair">
        <Field label="Amount" error={invalid === 'amount' ? 'Enter a positive duration.' : ''}>{#snippet children(link)}<Input type="number" min="1" bind:value={amount} {...link} />{/snippet}</Field>
        <Field label="Unit">
          {#snippet children(link)}
            <Select wrap={phone} bind:value={unit} {...link}>
              <option value="minutes">Minutes</option>
              <option value="hours">Hours</option>
              <option value="days">Days</option>
            </Select>
          {/snippet}
        </Field>
      </div>
    {/if}
    {#if phone && preview}
      <p class="return"><Icon name="carbon:time" size="sm" />Returns {preview}</p>
    {/if}
    {#if !phone}<div class="acts">{@render actions()}</div>{/if}
  </form>
</Modal>

<style>
  .custom {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .lead {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--text-sm);
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }

  .acts {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
  }

  .phone {
    container: wake / inline-size;
    gap: var(--space-2);
  }

  .phone :global(input),
  .phone :global(.select) {
    inline-size: 100%;
  }

  .phone :global(input) {
    padding-inline: var(--space-1);
    min-block-size: var(--target-min-touch);
  }

  .return {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--text-sm);
  }

  .phone .pair {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    padding-inline: var(--space-3);
  }

  .phone .pair :global(.field) {
    align-items: center;
    padding-block: var(--space-1);
    grid-template-columns: 36% minmax(0, 1fr);
  }

  .phone .pair :global(.field + .field) {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .phone .pair :global(input:not(:focus):not([aria-invalid='true'])) {
    color: var(--accent);
    border-color: transparent;
  }

  @container wake (inline-size < 19rem) {
    .phone .pair { padding-inline: var(--space-1); }
    .phone .pair :global(.field) { grid-template-columns: minmax(0, 1fr); gap: 0; }
    .phone .pair :global(input) { padding-inline: 0; }
  }
</style>
