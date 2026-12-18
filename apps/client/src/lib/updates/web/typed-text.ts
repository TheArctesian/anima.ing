/** Fields where the person typed text that no save followed yet (UPD-016, R-895). */
export interface TypedText {
  /** True when a field in the page holds text that the person typed and did not save. */
  held(): boolean;
  stop(): void;
}

type Field = HTMLInputElement | HTMLTextAreaElement | HTMLElement;

const isTextField = (target: EventTarget | null): target is Field =>
  target instanceof HTMLTextAreaElement
  || (target instanceof HTMLInputElement && !['checkbox', 'radio', 'range', 'button', 'submit', 'file', 'color'].includes(target.type))
  || (target instanceof HTMLElement && target.isContentEditable);

const textOf = (field: Field): string =>
  field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement ? field.value : (field.textContent ?? '');

/**
 * Watches typing on the document. A field counts from the person's first key in it until its form is submitted or
 * the field is empty again. A field with a value that the page set counts for nothing.
 */
export function trackTypedText(root: Document): TypedText {
  const typed = new Set<Field>();
  const onInput = (event: Event): void => {
    if (isTextField(event.target)) typed.add(event.target);
  };
  const onSubmit = (event: Event): void => {
    if (!(event.target instanceof HTMLFormElement)) return;
    for (const field of typed) if (event.target.contains(field)) typed.delete(field);
  };
  root.addEventListener('input', onInput, true);
  root.addEventListener('submit', onSubmit, true);
  return {
    held: () => {
      for (const field of typed) {
        if (!field.isConnected) typed.delete(field);
        else if (textOf(field).trim() !== '') return true;
      }
      return false;
    },
    stop: () => {
      root.removeEventListener('input', onInput, true);
      root.removeEventListener('submit', onSubmit, true);
    },
  };
}
