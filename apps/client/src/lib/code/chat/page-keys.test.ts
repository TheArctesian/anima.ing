// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { listKey, pageKey, type ListKeyPage } from './page-keys';
import { workspaceKey } from './workspace/shortcuts';

afterEach(() => {
  document.body.innerHTML = '';
});

/** A key pressed on `target`, after the part that holds it did or did not take it. */
function press(target: Element, key: string, init: KeyboardEventInit & { taken?: boolean } = {}): KeyboardEvent {
  const event = new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...init });
  if (init.taken === true) event.preventDefault();
  Object.defineProperty(event, 'target', { value: target });
  return event;
}

function place(html: string): HTMLElement {
  document.body.innerHTML = html;
  return document.querySelector<HTMLElement>('[data-at]') ?? expect.fail('no [data-at]');
}

describe('09 finding 1 (High): keys inside menus, pickers and dialogs are not the page’s', () => {
  it('moves to the next thread on Down from a plain button', () => {
    expect(pageKey(press(place('<button data-at>Row</button>'), 'ArrowDown'), true, document)).toEqual({ kind: 'move', by: 1 });
  });

  it('leaves Down to a kit menu, a listbox, a radio group and a dialog', () => {
    for (const role of ['menu', 'listbox', 'radiogroup', 'dialog']) {
      const item = place(`<div role="${role}"><button data-at>Choice</button></div>`);
      expect(pageKey(press(item, 'ArrowDown'), true, document), role).toBeNull();
    }
  });

  it('leaves a key that a part already took, such as Escape closing the @ list', () => {
    // jsdom has no contenteditable; a text area is a field where the person types too.
    const editor = place('<textarea data-at></textarea>');
    expect(pageKey(press(editor, 'Escape'), true, document)).toEqual({ kind: 'leave' });
    expect(pageKey(press(editor, 'Escape', { taken: true }), true, document)).toBeNull();
  });

  it('takes no key while a modal is open over the page, not even ⌘N', () => {
    const row = place('<button data-at>Row</button><div role="dialog" aria-modal="true"></div>');
    expect(pageKey(press(row, 'ArrowDown'), true, document)).toBeNull();
    expect(pageKey(press(row, 'n', { metaKey: true }), true, document)).toBeNull();
  });

  it('still takes ⌘⇧] from inside a part, so the thread can change from a scroll area', () => {
    const pane = place('<div data-own-keys><p data-at>Text</p></div>');
    expect(pageKey(press(pane, 'ArrowDown'), true, document)).toBeNull();
    expect(pageKey(press(pane, ']', { metaKey: true, shiftKey: true }), true, document)).toEqual({ kind: 'move', by: 1 });
  });
});

describe('08 band 17: ⌘B shows or hides the thread list', () => {
  it('takes ⌘B on a Mac and Ctrl+B elsewhere, but not a B the editor already took', () => {
    const field = place('<textarea data-at></textarea>');
    expect(pageKey(press(field, 'b', { metaKey: true }), true, document)).toEqual({ kind: 'inbox' });
    expect(pageKey(press(field, 'b', { ctrlKey: true }), false, document)).toEqual({ kind: 'inbox' });
    expect(pageKey(press(field, 'b', { metaKey: true, taken: true }), true, document)).toBeNull();
  });
});

describe('09 finding 16: the modifier is ⌘ on a Mac and Ctrl elsewhere', () => {
  it('leaves Ctrl+N to a Mac text field and takes it elsewhere', () => {
    const field = place('<textarea data-at></textarea>');
    expect(pageKey(press(field, 'n', { ctrlKey: true }), true, document)).toBeNull();
    expect(pageKey(press(field, 'n', { metaKey: true }), true, document)).toEqual({ kind: 'new' });
    expect(pageKey(press(field, 'n', { ctrlKey: true }), false, document)).toEqual({ kind: 'new' });
  });
});

it('opens the next Needs you chat with the platform shortcut outside typing or terminal input', () => {
  const row = place('<button data-at>Row</button>');
  const mac = { metaKey: true, shiftKey: true };
  expect(pageKey(press(row, 'F8', mac), true, document)).toEqual({ kind: 'nextNeedsYou' });
  expect(pageKey(press(row, 'F9', mac), true, document)).toEqual({ kind: 'doneNextNeedsYou' });
  expect(pageKey(press(row, 'F8', { ctrlKey: true, shiftKey: true }), false, document)).toEqual({ kind: 'nextNeedsYou' });
  expect(pageKey(press(row, 'F8', { ...mac, repeat: true }), true, document)).toBeNull();
  expect(pageKey(press(place('<textarea data-at></textarea>'), 'F8', mac), true, document)).toBeNull();
  expect(pageKey(press(place('<div data-code-terminal-keys><button data-at>Terminal</button></div>'), 'F8', mac), true, document)).toBeNull();
});

describe('TC6 workspace keys use desktop and browser bindings without taking terminal input', () => {
  it('matches the file, diff, terminal and preview shortcuts on desktop', () => {
    const field = place('<textarea data-at></textarea>');
    const desktop = { mac: true, web: false };
    expect(workspaceKey(press(field, 'p', { metaKey: true }), document, desktop)).toBe('filePicker.toggle');
    expect(workspaceKey(press(field, 'd', { metaKey: true }), document, desktop)).toBe('diff.toggle');
    expect(workspaceKey(press(field, 'j', { metaKey: true }), document, desktop)).toBe('terminal.toggle');
    expect(workspaceKey(press(field, 'J', { metaKey: true, shiftKey: true }), document, desktop)).toBe('preview.toggle');
  });

  it('keeps browser Print, a modal, and keys belonging to xterm with their current owner', () => {
    const field = place('<textarea data-at></textarea>');
    const web = { mac: false, web: true };
    const desktop = { mac: false, web: false };
    expect(workspaceKey(press(field, 'p', { ctrlKey: true }), document, web)).toBeUndefined();
    expect(workspaceKey(press(field, 'P', { shiftKey: true, altKey: true }), document, web)).toBe('filePicker.toggle');
    const terminal = place('<div data-code-terminal-keys><textarea data-at></textarea></div>');
    expect(workspaceKey(press(terminal, 'd', { ctrlKey: true }), document, desktop)).toBeUndefined();
    const row = place('<button data-at>Row</button><div aria-modal="true"></div>');
    expect(workspaceKey(press(row, 'p', { ctrlKey: true }), document, desktop)).toBeUndefined();
  });
});

describe('THR-016: a thread key acts over the order of the inbox', () => {
  function page(chosen: string | null, find?: (from: EventTarget | null) => void): ListKeyPage & { followed: string[]; searched: number } {
    const followed: string[] = [];
    const seen = { followed, searched: 0 };
    return Object.assign(seen, {
      order: ['a', 'b', 'c'], chosen, find,
      follow: (id: string) => { followed.push(id); },
      search: () => { seen.searched += 1; },
    });
  }

  it('follows the next thread down and stays on the open one at the end', () => {
    const middle = page('b');
    expect(listKey({ kind: 'move', by: 1 }, null, middle)).toBe(true);
    expect(middle.followed).toEqual(['c']);
    const last = page('c');
    listKey({ kind: 'move', by: 1 }, null, last);
    expect(last.followed).toEqual([]);
  });

  it('jumps to a place in the order', () => {
    const at = page(null);
    listKey({ kind: 'jump', place: 0 }, null, at);
    expect(at.followed).toEqual(['a']);
  });

  it('opens the search of the open thread, and leaves the key when no thread is open', () => {
    const asked: (EventTarget | null)[] = [];
    expect(listKey({ kind: 'find' }, null, page('a', (from) => asked.push(from)))).toBe(true);
    expect(asked).toEqual([null]);
    expect(listKey({ kind: 'find' }, null, page(null))).toBe(false);
  });

  it('puts the focus in the search field of the inbox', () => {
    const at = page(null);
    expect(listKey({ kind: 'search' }, null, at)).toBe(true);
    expect(at.searched).toBe(1);
  });
});

it('DS-10: the page leaves composition cancellation and shortcuts to the active input', () => {
  const field = place('<input data-at>');
  for (const init of [{ isComposing: true }, { keyCode: 229 }]) {
    expect(pageKey(press(field, 'Escape', init), false, document)).toBeNull();
    expect(pageKey(press(field, 'n', { ...init, ctrlKey: true }), false, document)).toBeNull();
  }
  expect(pageKey(press(field, 'Escape'), false, document)).toEqual({ kind: 'leave' });
});
