import { composes } from '../composer/picker/keys';
import { workspaceKey, type WorkspaceKey } from './workspace/shortcuts';
import { keyAction, moved, type KeyAction } from '$lib/agent-threads/keys';
import { DONE_NEXT_NEEDS_YOU, NEXT_NEEDS_YOU, parseChord, pressedIs } from '../palette/keys/keymap';

const ATTENTION_KEY = parseChord(NEXT_NEEDS_YOU);
const DONE_KEY = parseChord(DONE_NEXT_NEEDS_YOU);

/** A key of the page Code: one of the thread keys (THR-016), or ⌘N for a new thread (02 section 5.3). */
export type PageKey = KeyAction | { readonly kind: 'new' | 'inbox' | 'back' | 'forward' | 'settle' | 'pin' | 'details' | 'nextNeedsYou' | 'doneNextNeedsYou' };

/**
 * T3 Code's keys of the page beyond THR-016: ⌘N, ⌘B, ⌘[ and ⌘] (no Shift); ⇧⌘S settles and ⇧⌘P pins the open thread;
 * ⇧⌘B shows or hides its details.
 */
const PLAIN_MOD: Readonly<Record<string, PageKey>> = { n: { kind: 'new' }, b: { kind: 'inbox' }, '[': { kind: 'back' }, ']': { kind: 'forward' } };
const SHIFT_MOD: Readonly<Record<string, PageKey>> = { s: { kind: 'settle' }, p: { kind: 'pin' }, b: { kind: 'details' } };

/**
 * Parts that use the arrow keys, Escape and Enter themselves: a key that starts in one is theirs, never the page's.
 * `[data-own-keys]` marks a scroll area whose arrows scroll it.
 */
const OWN_KEYS = ['menu', 'menubar', 'dialog', 'alertdialog', 'listbox', 'radiogroup', 'toolbar', 'tree', 'grid']
  .map((role) => `[role="${role}"]`)
  .concat('[data-own-keys]')
  .join(', ');

/** A modal over the page: the palette, a `Modal`, a native dialog. The page under it takes no key (finding 16). */
const MODAL = 'dialog[open], [aria-modal="true"]';

function typing(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || (target instanceof HTMLElement && target.isContentEditable);
}

function attentionKey(event: KeyboardEvent, mac: boolean): PageKey | null {
  if (event.repeat || typing(event.target)) return null;
  if (ATTENTION_KEY !== null && pressedIs(event, ATTENTION_KEY, mac)) return { kind: 'nextNeedsYou' };
  return DONE_KEY !== null && pressedIs(event, DONE_KEY, mac) ? { kind: 'doneNextNeedsYou' } : null;
}

/** ⌘N, ⌘B (08 band 17), ⌘[ and ⌘] (band 19), ⇧⌘S and ⇧⌘P: the page's own chords, from anywhere on it. */
function ownKey(event: KeyboardEvent, mod: boolean): PageKey | undefined {
  if (!mod || event.altKey) return undefined;
  return (event.shiftKey ? SHIFT_MOD : PLAIN_MOD)[event.key.toLowerCase()];
}

/**
 * What the page does with a key, or `null` when the key is not the page's: a part already used it (`defaultPrevented`),
 * it starts inside a menu, list, picker or dialog, or a modal is open (09 findings 1, 9 and 16). The modifier is ⌘ on a
 * Mac and Ctrl elsewhere, so Ctrl+N stays "next line" in a Mac text field.
 */
export function pageKey(event: KeyboardEvent, mac: boolean, doc: Document): PageKey | null {
  if (event.defaultPrevented || composes(event) || doc.querySelector(MODAL) !== null) return null;
  if (event.target instanceof Element && event.target.closest('[data-code-terminal-keys]') !== null) return null;
  const attention = attentionKey(event, mac);
  if (attention !== null) return attention;
  const mod = mac ? event.metaKey : event.ctrlKey;
  const own = ownKey(event, mod);
  if (own !== undefined) return own;
  // The ⌘ keys (previous and next, ⌘1 to ⌘9) still act from inside a part; its plain keys are its own.
  if (!mod && event.target instanceof Element && event.target.closest(OWN_KEYS) !== null) return null;
  // The other control key (Ctrl on a Mac, the Windows key elsewhere) reads as a different chord: no page key.
  const other = mac ? event.ctrlKey : event.metaKey;
  return keyAction({ key: event.key, mod, shift: event.shiftKey, alt: event.altKey || other, typing: typing(event.target) });
}

/** Keep a keyboard selection in the inbox only when it started on a thread there. */
export function focusThreadRow(page: HTMLElement | undefined, id: string, from: EventTarget | null): boolean {
  if (!(from instanceof Element) || from.closest('.inbox [data-thread]') === null) return false;
  const row = page?.querySelector<HTMLElement>(`.inbox [data-thread="${CSS.escape(id)}"] > .main`);
  row?.focus();
  return row != null;
}

/** Return focus to the element that opened a pane; when it is gone, to the details toggle of the page. */
export function focusOpener(opener: HTMLElement | null, page: HTMLElement | undefined): void {
  if (opener?.isConnected) opener.focus();
  else page?.querySelector<HTMLElement>('[data-details-toggle] button')?.focus();
}

/** What a thread key acts on: the order of the inbox, the open thread and the page's own parts. */
export interface ListKeyPage {
  readonly order: readonly string[];
  readonly chosen: string | null;
  follow(id: string, from: EventTarget | null): void;
  search(): void;
  /** Opens the search of the open thread; undefined while no thread is open. */
  readonly find: ((from: EventTarget | null) => void) | undefined;
}

/** Does what `action` names over the order of the inbox; false when it is not the page's to do. */
export function listKey(action: KeyAction, target: EventTarget | null, page: ListKeyPage): boolean {
  switch (action.kind) {
    case 'move':
    case 'jump': {
      const { order, chosen } = page;
      const next = order[action.kind === 'jump' ? action.place : moved(order.indexOf(chosen ?? ''), action.by, order.length)];
      if (next !== undefined && next !== chosen) page.follow(next, target);
      return true;
    }
    case 'search':
      page.search();
      return true;
    case 'leave':
      if (target instanceof HTMLElement) target.blur();
      return true;
    case 'find':
      page.find?.(target);
      return page.find !== undefined;
    // The timeline folds each work group by itself (T3 Code): there is no switch of every tool call.
    case 'tools':
    case 'help':
      return false;
  }
}

export function handlePageKey(event: KeyboardEvent, mac: boolean, workspace: (panel: WorkspaceKey) => boolean, handle: (action: PageKey) => boolean): void {
  const panel = workspaceKey(event, document);
  if (panel !== undefined && workspace(panel)) {
    event.preventDefault();
    return;
  }
  const action = pageKey(event, mac, document);
  if (action !== null && handle(action)) event.preventDefault();
}

interface PageActions {
  newThread(): void;
  toggleInbox(): Promise<void>;
  step(by: -1 | 1): void;
  mark(action: 'settle' | 'pin'): void;
  details(): void;
}

export function pageActions(kind: string, actions: PageActions): boolean {
  if (kind === 'new') actions.newThread();
  else if (kind === 'inbox') void actions.toggleInbox();
  else if (kind === 'back' || kind === 'forward') actions.step(kind === 'back' ? -1 : 1);
  else if (kind === 'settle' || kind === 'pin') actions.mark(kind);
  else if (kind === 'details') actions.details();
  else return false;
  return true;
}

export function inboxShortcut(mac: boolean): string | undefined {
  if (typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches) return undefined;
  return mac ? '⌘B' : 'Ctrl+B';
}
