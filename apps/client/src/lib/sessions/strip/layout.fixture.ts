// Test files mock `$lib/sessions/api` and `$lib/sessions/sessions.svelte` so the layout uses `fake.api`, `fake.port` and `fake.sessions`.
import { readFileSync } from 'node:fs';
import { createRawSnippet, flushSync, mount, unmount, type Component } from 'svelte';
import { compile } from 'svelte/compiler';
import { vi } from 'vitest';
import type { SessionsApi } from '../api';
import type { PopOutPort, SessionPort, Sessions } from '../sessions.svelte';
import { FakeTerminalSocket } from '../tunnel/terminal/fake/socket.fixture';
import { FakeResizeObserver, fakeApi, type ApiCalls, type HubAnswers } from '../view/view.fixture.svelte';

interface SpiedPort extends SessionPort {
  readonly start: ReturnType<typeof vi.fn<SessionPort['start']>>;
  readonly end: ReturnType<typeof vi.fn<SessionPort['end']>>;
}

export const fake = {
  api: undefined as unknown as SessionsApi,
  calls: undefined as unknown as ApiCalls,
  answers: undefined as unknown as HubAnswers,
  port: undefined as unknown as SpiedPort,
  popOut: undefined as PopOutPort | undefined,
  sessions: undefined as unknown as Sessions,
};

export function spiedSessions(create: (port: SessionPort, popOut?: PopOutPort) => Sessions, port: SessionPort): Sessions {
  fake.port = { start: vi.fn((deviceId: string) => port.start(deviceId)), end: vi.fn((id: string) => port.end(id)) };
  fake.sessions = create(fake.port, fake.popOut);
  return fake.sessions;
}

export const keyframes: Keyframe[][] = [];

let app: ReturnType<typeof mount> | undefined;

/** jsdom has no Web Animations; this one finishes at once so outros complete. */
function finishingAnimate(frames: Keyframe[]) {
  keyframes.push(frames);
  return {
    cancel: () => undefined,
    currentTime: 0,
    playState: 'finished',
    effect: null,
    set onfinish(done: () => void) {
      queueMicrotask(done);
    },
  };
}

const stubs: Record<string, unknown> = {
  animate: finishingAnimate,
  setPointerCapture: () => undefined,
  releasePointerCapture: () => undefined,
  hasPointerCapture: () => true,
};

let restore: (() => void)[] = [];

export function prepare(): void {
  ({ api: fake.api, calls: fake.calls, answers: fake.answers } = fakeApi());
  keyframes.length = 0;
  for (const [name, value] of Object.entries(stubs)) {
    Object.defineProperty(Element.prototype, name, { value, configurable: true });
  }
  FakeTerminalSocket.reset();
  FakeResizeObserver.observers = [];
  const saved = { WebSocket: globalThis.WebSocket, ResizeObserver: globalThis.ResizeObserver };
  globalThis.WebSocket = FakeTerminalSocket as unknown as typeof WebSocket;
  globalThis.ResizeObserver = FakeResizeObserver as unknown as typeof ResizeObserver;
  restore = [
    () => {
      Object.assign(globalThis, saved);
    },
  ];
}

export async function cleanup(): Promise<void> {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
  for (const name of Object.keys(stubs)) Reflect.deleteProperty(Element.prototype, name);
  for (const undo of restore.reverse()) undo();
  restore = [];
}

export async function settle(): Promise<void> {
  for (let tick = 0; tick < 10; tick += 1) {
    await Promise.resolve();
    flushSync();
  }
}

/** Comes after mount: the layout's motion preference reads `matchMedia` once at mount, and the strip tests rely on its absence. */
function giveMatchMedia(): void {
  const saved = window.matchMedia;
  window.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
    addListener: () => undefined,
    removeListener: () => undefined,
  })) as unknown as typeof window.matchMedia;
  restore.push(() => {
    window.matchMedia = saved;
  });
}

export function show(layout: Component<{ children: ReturnType<typeof createRawSnippet> }>, popOut?: PopOutPort): Sessions {
  fake.popOut = popOut;
  const children = createRawSnippet(() => ({ render: () => '<p id="page">page</p>' }));
  app = mount(layout, { target: document.body, props: { children } });
  flushSync();
  giveMatchMedia();
  return fake.sessions;
}

export const request = { deviceId: 'web-1', deviceName: 'web-1', protocol: 'SSH', origin: null } as const;

export const tabs = () => [...document.querySelectorAll<HTMLElement>('[role="tab"]')];

export const visiblePanels = () =>
  [...document.querySelectorAll('[role="tabpanel"]')].filter((panel) => !panel.closest('[hidden]'));

/** A pane's first measure starts the session, as in a browser. */
export async function openStarted(sessions: Sessions, origin: DOMRect | null = null): Promise<string> {
  const id = sessions.openSession({ ...request, origin });
  flushSync();
  FakeResizeObserver.resize(800, 600);
  await settle();
  return id;
}

function addDeclarations(rules: Map<string, Map<string, string>>, selector: string, body: string): void {
  const rule = rules.get(selector) ?? new Map<string, string>();
  for (const declaration of body.split(';')) {
    const [property = '', ...value] = declaration.split(':').map((part) => part.trim());
    if (property !== '') rule.set(property, value.join(':'));
  }
  rules.set(selector, rule);
}

export function componentRules(file: string): Map<string, Map<string, string>> {
  const source = readFileSync(new URL(file, import.meta.url), 'utf8');
  const code = (compile(source, { filename: file, css: 'external' }).css?.code ?? '').replaceAll(/\/\*[\s\S]*?\*\//g, '');
  const rules = new Map<string, Map<string, string>>();
  // Only rules at the top level: a rule inside @media or @container holds for some widths only. A selector that
  // comes again adds to the declarations it has.
  let depth = 0;
  let start = 0;
  let selector = '';
  for (let at = 0; at < code.length; at += 1) {
    if (code[at] === '{') {
      if (depth === 0) selector = code.slice(start, at).trim();
      depth += 1;
      start = at + 1;
    } else if (code[at] === '}') {
      depth -= 1;
      if (depth === 0 && !selector.startsWith('@')) addDeclarations(rules, selector.replaceAll(/\.svelte-[\w-]+/g, '').trim(), code.slice(start, at));
      start = at + 1;
    }
  }
  return rules;
}

/** The flex basis a rule sets, from `flex-basis` or the `flex` shorthand; undefined when it sets neither. */
export function flexBasis(rule: Map<string, string> | undefined): string | undefined {
  const basis = rule?.get('flex-basis');
  if (basis !== undefined) return basis;
  const flex = rule?.get('flex');
  if (flex === undefined) return undefined;
  if (['none', 'auto', 'initial'].includes(flex)) return 'auto';
  const parts = flex.split(/\s+(?![^(]*\))/);
  return parts.find((part) => !/^\d*\.?\d+$/.test(part)) ?? '0';
}
