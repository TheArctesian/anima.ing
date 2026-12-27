<script lang="ts">
  import { onMount, tick } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { AgentThreadQuestionAnswer } from '$lib/hub/generated/graphql';
  import type { ControlOffer } from '../api';

  interface Props {
    request: ControlOffer['requests'][number];
    disabled: boolean;
    send: (answers: AgentThreadQuestionAnswer[]) => void;
  }

  const { request, disabled, send }: Props = $props();
  const formId = $props.id();

  function answer(event: SubmitEvent & { currentTarget: HTMLFormElement }): void {
    event.preventDefault();
    if (disabled) return;
    const form = new FormData(event.currentTarget);
    const answers = (request.questions ?? []).map((question, index) => {
      const chosen = form.getAll(`choice-${index}`);
      const text = form.get(`text-${index}`);
      const useText = question.freeText && (question.many || question.choices.length === 0 || chosen.includes('free-text'));
      return {
        key: question.key,
        values: [
          ...question.choices.filter((_choice, index) => chosen.includes(String(index))).map(({ id }) => ({ kind: 'choice' as const, id })),
          ...(useText && typeof text === 'string' && text.trim() !== '' ? [{ kind: 'free_text' as const, text }] : []),
        ],
      };
    });
    const missing = answers.findIndex(({ values }, index) =>
      values.length === 0 || (values.length > 1 && request.questions?.[index]?.many === false));
    if (answers.length === 0 || missing !== -1) {
      invalid = missing;
      const field = event.currentTarget.querySelectorAll('fieldset')[missing];
      const target = field?.querySelector<HTMLTextAreaElement>('textarea') ?? field?.querySelector('input');
      void tick().then(() => {
        target?.focus();
        field?.querySelector('legend')?.scrollIntoView({ block: 'nearest', behavior: 'instant' });
      });
      return;
    }
    invalid = null;
    send(answers);
  }

  let invalid = $state<number | null>(null);

  // The phone bar can cover a focused reply after rotation. Keep visible controls stationary.
  let formElement: HTMLFormElement;

  onMount(() => {
    const viewport = window.visualViewport;
    const resize = () => {
      if (formElement.contains(document.activeElement)) revealAnswer(document.activeElement);
    };
    window.addEventListener('resize', resize);
    viewport?.addEventListener('resize', resize);
    return () => {
      window.removeEventListener('resize', resize);
      viewport?.removeEventListener('resize', resize);
    };
  });

  function revealAnswer(control: EventTarget | null): void {
    if (!(control instanceof HTMLElement)) return;
    requestAnimationFrame(() => {
      if (document.activeElement !== control) return;
      const box = control.getBoundingClientRect();
      const x = box.left + box.width / 2;
      const visible = [box.top + 2, box.bottom - 2].every(y => control.contains(document.elementFromPoint(x, y)));
      if (!visible) control.scrollIntoView({ block: 'center', behavior: 'instant' });
    });
  }

  function edit(event: Event & { currentTarget: HTMLFieldSetElement }, index: number): void {
    if (event.target instanceof HTMLTextAreaElement) {
      const written = event.currentTarget.querySelector<HTMLInputElement>('input[value="free-text"]');
      if (written) written.checked = true;
    }
    if (invalid === index) invalid = null;
  }
</script>

<form onsubmit={answer} bind:this={formElement} onfocusin={(event) => { revealAnswer(event.target); }}>
  {#each request.questions ?? [] as question, index (question.key)}
    {@const legendId = formId + '-question-' + String(index)}
    {@const errorId = invalid === index ? formId + '-error-' + String(index) : undefined}
    {@const validation = { 'aria-describedby': errorId ? legendId + ' ' + errorId : undefined, 'aria-invalid': invalid === index }}
    <fieldset {disabled} oninput={(event) => { edit(event, index); }}>
      <legend id={legendId}>{question.text}</legend>
      {#if errorId}
        <p role="status" id={errorId}>{question.freeText ? 'Answer each question before sending.' : question.many ? 'Select at least one option.' : 'Choose one option.'}</p>
      {/if}
      {#each question.choices as choice, choiceIndex (choice.id)}
        <label class="remote-choice">
          {#if question.many}
            <input {...validation} type="checkbox" name="choice-{index}" value={String(choiceIndex)} />
          {:else}
            <input {...validation} type="radio" name="choice-{index}" value={String(choiceIndex)} />
          {/if}
          {choice.label}
        </label>
      {/each}
      {#if question.freeText}
        {#if !question.many && question.choices.length > 0}
          <label class="remote-choice"><input {...validation} type="radio" name="choice-{index}" value="free-text" /> Write an answer</label>
          <textarea {...validation} aria-label="Written answer for {question.text}" name="text-{index}" rows="2"></textarea>
        {:else}
          <label for="{formId}-{index}">Write an answer
            <textarea {...validation} id="{formId}-{index}" name="text-{index}" rows="2"></textarea>
          </label>
        {/if}
      {/if}
    </fieldset>
  {/each}
  {#if invalid === -1}<p role="status">No questions are available to answer.</p>{/if}
  <div class="remote-actions">
    <FormButton reflow size="lg" tone="primary" type="submit" {disabled}>Send answer</FormButton>
  </div>
</form>
