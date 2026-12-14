// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import type { HubResult } from '$lib/hub/hub';
import ComposeEditor from './ComposeEditor.svelte';
import type { ApplyCalls, ComposeCheck, ComposeFromRun } from './api';

let editor: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (editor !== undefined) await unmount(editor);
  document.body.replaceChildren();
});

function open(calls: Pick<ApplyCalls, 'check' | 'fromRun'>): void {
  editor = mount(ComposeEditor, { target: document.body, props: { calls, compose: '', environment: '', syntax: null, tooLarge: false } });
  flushSync();
}

function control(label: string): HTMLButtonElement {
  const found = [...document.querySelectorAll('button')].find((button) => button.textContent.trim() === label);
  if (found === undefined) throw new Error(`Missing ${label}`);
  return found;
}

function set(selector: string, value: string): HTMLTextAreaElement {
  const field = document.querySelector<HTMLTextAreaElement>(selector);
  if (field === null) throw new Error(`Missing ${selector}`);
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  return field;
}

async function settle(): Promise<void> {
  await Promise.resolve();
  flushSync();
}

it('H84 keeps Environment file values out of syntax diagnostics and opens the exact problem location', async () => {
  const check = vi.fn(async (): Promise<HubResult<ComposeCheck>> => ({ ok: true, value: {
    syntaxValid: false,
    problems: [{ code: 'WRONG_TYPE', severity: 'ERROR', line: 3, column: 5, serviceNumber: 1, key: 'ports' }],
    cut: false,
  } }));
  const fromRun = vi.fn();
  const compose = 'services:\n  web:\n    ports: ${SITE_LABEL}\n';
  open({ check, fromRun });
  control('Environment file0').click();
  flushSync();
  set('.pane:not([hidden]) textarea', 'SITE_LABEL=synthetic-local-demo');
  control('Compose file').click();
  flushSync();
  const field = set('.pane:not([hidden]) textarea', compose);
  control('Check syntax').click();
  await settle();
  expect(check).toHaveBeenCalledExactlyOnceWith(compose);
  expect(fromRun).not.toHaveBeenCalled();
  control('Line 3, column 5 · Error · Wrong type · Service 1 · ports').click();
  expect(document.activeElement).toBe(field);
  expect(field.selectionStart).toBe(compose.indexOf('ports'));
});

it('H84 ignores an earlier conversion after an edit and applies only the selected local preview', async () => {
  const earlier = 'docker run --label site=$SITE_LABEL nginx:1.26';
  const latest = 'docker run --label site=$SITE_LABEL nginx:1.27';
  const converted = (image: string): HubResult<ComposeFromRun> => ({ ok: true, value: {
    composeFile: `services:\n  web:\n    image: ${image}\n`, refusal: null, refusedAt: null, notes: [], notConverted: ['--cidfile'],
  } });
  let finish: (value: HubResult<ComposeFromRun>) => void = () => { throw new Error('Earlier command was not submitted'); };
  const fromRun = vi.fn((command: string) => command === earlier
    ? new Promise<HubResult<ComposeFromRun>>((resolve) => { finish = resolve; })
    : Promise.resolve(converted('nginx:1.27')));
  const check = vi.fn();
  open({ check, fromRun });
  control('From docker run').click();
  flushSync();
  set('.pane:not([hidden]) textarea', earlier);
  control('Convert').click();
  set('.pane:not([hidden]) textarea', latest);
  finish(converted('nginx:1.26'));
  await settle();
  expect(document.querySelector('.preview')).toBeNull();
  control('Convert').click();
  await settle();
  expect(document.querySelector('[aria-label="Conversion notes"]')?.textContent).toContain('--cidfile');
  control('Use this file').click();
  flushSync();
  expect(document.querySelector<HTMLTextAreaElement>('.pane:not([hidden]) textarea')?.value).toContain('nginx:1.27');
  expect(fromRun.mock.calls).toEqual([[earlier], [latest]]);
  expect(check).not.toHaveBeenCalled();
});
