// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { watchActivity, type Activity } from '../activity';

let clock = 1_000;
let watching: Activity | undefined;

function watch(): Activity {
  watching = watchActivity(window, () => clock);
  return watching;
}

afterEach(() => {
  watching?.stop();
  watching = undefined;
  document.body.innerHTML = '';
  clock = 1_000;
});

function field(html: string): HTMLInputElement | HTMLTextAreaElement {
  document.body.innerHTML = html;
  const found = document.querySelector<HTMLInputElement | HTMLTextAreaElement>('input, textarea');
  if (found === null) throw new Error('no field');
  return found;
}

function type(target: HTMLInputElement | HTMLTextAreaElement, text: string): void {
  target.dispatchEvent(new FocusEvent('focusin', { bubbles: true }));
  target.value = text;
  target.dispatchEvent(new InputEvent('input', { bubbles: true }));
}

describe('the input of the window (UPD-003)', () => {
  it('UPD-003: the watch starts at its own start, and each key or pointer input moves the time', () => {
    const activity = watch();
    expect(activity.lastInputAt()).toBe(1_000);
    for (const [at, event] of [
      [2_000, new KeyboardEvent('keydown', { bubbles: true })],
      [3_000, new Event('pointermove', { bubbles: true })],
      [4_000, new WheelEvent('wheel', { bubbles: true })],
    ] as const) {
      clock = at;
      document.body.dispatchEvent(event);
      expect(activity.lastInputAt()).toBe(at);
    }
  });

  it('UPD-003: after a stop the window is no longer watched', () => {
    const activity = watch();
    activity.stop();
    clock = 9_000;
    document.body.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true }));
    expect(activity.lastInputAt()).toBe(1_000);
  });
});

describe('typed text that is not saved (UPD-003)', () => {
  it('UPD-003: text typed in a field is unsaved; the field given back its first value is not', () => {
    const activity = watch();
    const name = field('<input type="text" value="router" />');
    type(name, 'router-2');
    expect(activity.unsavedText()).toBe(true);
    type(name, 'router');
    expect(activity.unsavedText()).toBe(false);
  });

  it('UPD-003: a field that was only visited holds nothing unsaved', () => {
    const activity = watch();
    field('<textarea>notes</textarea>').dispatchEvent(new FocusEvent('focusin', { bubbles: true }));
    expect(activity.unsavedText()).toBe(false);
  });

  it('UPD-003: a submit of its form saves the typed text', () => {
    const activity = watch();
    const input = field('<form><input name="n" /></form>');
    type(input, 'nas-1');
    input.form?.dispatchEvent(new SubmitEvent('submit', { bubbles: true, cancelable: true }));
    expect(activity.unsavedText()).toBe(false);
  });

  it('UPD-003: a field that left the page holds no unsaved text', () => {
    const activity = watch();
    type(field('<input />'), 'draft');
    document.body.innerHTML = '';
    expect(activity.unsavedText()).toBe(false);
  });

  it('UPD-003: a check box, a read-only field and a disabled field are not text that a person types', () => {
    const activity = watch();
    for (const html of ['<input type="checkbox" />', '<input readonly />', '<textarea disabled></textarea>']) {
      type(field(html), 'x');
      expect(activity.unsavedText()).toBe(false);
    }
  });
});
