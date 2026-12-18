/** The keyboard and pointer input that makes the window not idle (UPD-003). */
const INPUT_EVENTS = ['keydown', 'pointerdown', 'pointermove', 'wheel', 'touchstart'] as const;

/** The `type` of an input that holds text that a person types; '' is an input with no type. */
const TEXT_TYPES = new Set(['', 'text', 'search', 'email', 'url', 'tel', 'password', 'number']);

type TextField = HTMLInputElement | HTMLTextAreaElement;

function textField(target: EventTarget | null): TextField | null {
  if (target instanceof HTMLTextAreaElement) return target.readOnly || target.disabled ? null : target;
  if (target instanceof HTMLInputElement && TEXT_TYPES.has(target.getAttribute('type')?.toLowerCase() ?? '')) {
    return target.readOnly || target.disabled ? null : target;
  }
  return null;
}

/** What the window tells the idle rule. No value of a field leaves this module, and none is logged (LOG-007). */
export interface Activity {
  lastInputAt(): number;
  /** A field in the page holds text that differs from what it held when the person came to it, and no form sent it. */
  unsavedText(): boolean;
  stop(): void;
}

/**
 * Watches the window from its start. A field counts from its first focus: its value then is the saved one, and a
 * submit of its form saves it again. A field that leaves the page drops out. A value that the page changes after the
 * focus counts as typed, so the rule errs toward no restart.
 */
export function watchActivity(target: Window, now: () => number): Activity {
  let last = now();
  const saved = new Map<TextField, string>();
  const onInput = (): void => {
    last = now();
  };
  const onFocus = (event: Event): void => {
    const field = textField(event.target);
    if (field !== null && !saved.has(field)) saved.set(field, field.value);
  };
  const onSubmit = (event: Event): void => {
    if (!(event.target instanceof HTMLFormElement)) return;
    for (const field of saved.keys()) if (field.form === event.target) saved.set(field, field.value);
  };
  for (const name of INPUT_EVENTS) target.addEventListener(name, onInput, { capture: true, passive: true });
  target.addEventListener('focusin', onFocus, { capture: true });
  target.addEventListener('submit', onSubmit, { capture: true });

  function unsavedText(): boolean {
    for (const [field, value] of saved) {
      if (!field.isConnected) saved.delete(field);
      else if (field.value !== value) return true;
    }
    return false;
  }

  return {
    lastInputAt: () => last,
    unsavedText,
    stop: () => {
      for (const name of INPUT_EVENTS) target.removeEventListener(name, onInput, { capture: true });
      target.removeEventListener('focusin', onFocus, { capture: true });
      target.removeEventListener('submit', onSubmit, { capture: true });
      saved.clear();
    },
  };
}
