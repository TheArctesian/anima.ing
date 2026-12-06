// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import Dictation from './Dictation.svelte';
import { hasVoiceShell, voiceAction, type VoiceStatus } from './native';

vi.mock('./native', () => ({ hasVoiceShell: vi.fn(), voiceAction: vi.fn() }));

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  vi.resetAllMocks();
  document.body.replaceChildren();
});

async function composer(onDraft: (text: string) => void, onProblem = vi.fn()): Promise<HTMLFormElement> {
  const form = document.createElement('form');
  document.body.append(form);
  app = mount(Dictation, { target: form, props: { onDraft, onProblem } });
  flushSync();
  await tick();
  return form;
}

function findButton(form: HTMLFormElement, label: string): HTMLButtonElement | null {
  return form.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
}

function button(form: HTMLFormElement, label: string): HTMLButtonElement {
  return findButton(form, label) ?? expect.fail(`Missing control: ${label}`);
}

it('inserts one confirmed transcript into the focused draft after the keyboard shortcut', async () => {
  vi.mocked(hasVoiceShell).mockReturnValue(true);
  vi.mocked(voiceAction).mockImplementation((action) => Promise.resolve(
    action === 'probe' ? { state: 'idle' }
      : action === 'finish' ? { state: 'done', text: 'The next sentence.' }
        : { state: 'recording', level: 0.5 },
  ));
  const draft = vi.fn();
  const form = await composer(draft);
  const start = button(form, 'Start voice input');
  start.focus();
  start.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, metaKey: true, shiftKey: true, code: 'KeyD' }));
  await tick();
  expect(draft).not.toHaveBeenCalled();
  expect(button(form, 'Finish voice input').disabled).toBe(false);
  button(form, 'Finish voice input').click();
  await tick();
  expect(draft).toHaveBeenCalledExactlyOnceWith('The next sentence.');
  const startId = vi.mocked(voiceAction).mock.calls.find(([action]) => action === 'start')?.[1];
  expect(startId).toEqual(expect.any(String));
  expect(voiceAction).toHaveBeenCalledWith('finish', startId);
});

it('drops a late native transcript after cancel without writing it to a draft', async () => {
  vi.mocked(hasVoiceShell).mockReturnValue(true);
  const held = Promise.withResolvers<VoiceStatus>();
  vi.mocked(voiceAction).mockImplementation((action) =>
    action === 'finish' ? held.promise : Promise.resolve(
      action === 'start' ? { state: 'recording', level: 0.5 } : { state: 'idle' },
    ));
  const draft = vi.fn();
  const form = await composer(draft);
  button(form, 'Start voice input').click();
  await tick();
  button(form, 'Finish voice input').click();
  await tick();
  button(form, 'Cancel voice input').click();
  held.resolve({ state: 'done', text: 'Late transcript' });
  await tick();
  expect(draft).not.toHaveBeenCalled();
  expect(button(form, 'Start voice input')).not.toBeNull();
  const startId = vi.mocked(voiceAction).mock.calls.find(([action]) => action === 'start')?.[1];
  expect(voiceAction).toHaveBeenCalledWith('cancel', startId);
});

it('leaves the microphone unavailable when the same-device recognizer is absent', async () => {
  vi.mocked(hasVoiceShell).mockReturnValue(true);
  vi.mocked(voiceAction).mockResolvedValue({ state: 'unavailable' });
  const form = await composer(vi.fn());
  expect(findButton(form, 'Start voice input')).toBeNull();
  expect(voiceAction).toHaveBeenCalledTimes(1);
});
