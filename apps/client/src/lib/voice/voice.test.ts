// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { VoiceResult, VoiceShell, VoiceStatus } from '$lib/desktop/voice/shell';
import type { ModelCopy } from '$lib/model-copies/api';
import { speechModelOf, type SpeechModel, type SpeechParts } from './api';
import { SPEECH_SOURCE, hearingOf, notHearing } from './voice';
import { VoiceControl } from './voice.svelte';

const copyIn = (state: ModelCopy['state'], more: Partial<ModelCopy> = {}): ModelCopy =>
  ({ id: 'copy-1', place: { kind: 'MACHINE', id: 'mac', name: 'mac' }, repository: SPEECH_SOURCE, state, progress: null, reason: null, ...more }) as ModelCopy;

const READY: VoiceStatus = {
  talk: false,
  key: 'option_space',
  keyProblem: null,
  microphone: 'allowed',
  accessibility: false,
  models: { on: false, speech: { copy: null, state: 'off', reason: null } },
};

interface World {
  readonly control: VoiceControl;
  readonly calls: string[];
}

function world(status: VoiceStatus, copy: ModelCopy | null, refuse?: string): World {
  const calls: string[] = [];
  let now = status;
  const answer = (name: string, change: Partial<VoiceStatus> = {}): Promise<VoiceResult> => {
    calls.push(name);
    if (name === refuse) return Promise.resolve({ ok: false, problem: 'models' });
    now = { ...now, ...change };
    return Promise.resolve({ ok: true, status: now });
  };
  const shell: VoiceShell = {
    read: () => answer('read'),
    askMicrophone: () => answer('ask', { microphone: 'allowed' }),
    speechOn: (id) => answer(`speech ${id}`),
    talk: (talk, key) => answer(`talk ${String(talk)} ${key}`, { talk, key }),
    off: () => Promise.resolve(null),
    openSettings: () => Promise.resolve(null),
  };
  let here = copy;
  const model: SpeechModel = {
    find: () => Promise.resolve({ ok: true, value: { device: 'mac', copy: here } }),
    download: () => Promise.resolve({ ok: true, value: copyIn('QUEUED') }),
    remove: (id) => {
      calls.push(`remove ${id}`);
      here = null;
      return Promise.resolve({ ok: true, value: null });
    },
  };
  return { control: new VoiceControl(shell, model), calls };
}

afterEach(() => {
  vi.useRealTimers();
});

describe('the speech model as the person sees it', () => {
  it('follows the copy of this Mac', () => {
    expect(hearingOf(null)).toEqual({ kind: 'none' });
    const progress = { bytes: 168, totalBytes: 672, bytesPerSecond: 1, secondsLeft: null };
    expect(hearingOf(copyIn('DOWNLOADING', { progress }))).toEqual({ kind: 'moving', words: 'Downloading, 25%', part: 0.25 });
    expect(hearingOf(copyIn('VALIDATED'))).toEqual({ kind: 'ready' });
    expect(hearingOf(copyIn('FAILED', { reason: 'no space' }))).toEqual({ kind: 'failed', reason: 'no space' });
  });

  it('says why the key gives no words', () => {
    const on = { ...READY, talk: true, models: { on: true, speech: { copy: 'copy-1', state: 'ready', reason: null } } };
    expect(notHearing(on)).toBeNull();
    expect(notHearing({ ...on, keyProblem: 'taken' })).toContain('⌥ Space');
    expect(notHearing({ ...on, microphone: 'denied' })).toContain('microphone');
    expect(notHearing({ ...on, models: null })).toContain('daemon');
  });
});

describe('talk from this Mac (VOC-001, VOC-022)', () => {
  it('turns on only with the model, the microphone and a daemon', async () => {
    for (const [status, copy] of [[{ ...READY, microphone: 'not_asked' }, copyIn('VALIDATED')], [READY, null], [{ ...READY, models: null }, copyIn('VALIDATED')]] as const) {
      const { control } = world(status, copy);
      await control.load();
      expect(control.ready).toBe(false);
    }
  });

  it('loads the model before it takes the key, and takes no key when the model is refused', async () => {
    const works = world(READY, copyIn('VALIDATED'));
    await works.control.load();
    await works.control.turnOn();
    expect(works.calls).toEqual(['read', 'speech copy-1', 'talk true option_space']);
    expect(works.control.status?.talk).toBe(true);

    const refused = world(READY, copyIn('VALIDATED'), 'speech copy-1');
    await refused.control.load();
    await refused.control.turnOn();
    expect(refused.calls).toEqual(['read', 'speech copy-1']);
    expect(refused.control.problem).not.toBeNull();
  });

  it('turns voice off before it removes the model, and keeps the model when that is refused', async () => {
    const on = { ...READY, talk: true };
    const works = world(on, copyIn('VALIDATED'));
    await works.control.load();
    await works.control.removeModel();
    expect(works.calls).toEqual(['read', 'talk false option_space', 'remove copy-1']);
    expect(works.control.hearing).toEqual({ kind: 'none' });

    const refused = world(on, copyIn('VALIDATED'), 'talk false option_space');
    await refused.control.load();
    await refused.control.removeModel();
    expect(refused.calls).not.toContain('remove copy-1');
  });

  it('reads again while the model downloads, and stops with the page', async () => {
    vi.useFakeTimers();
    const { control, calls } = world(READY, copyIn('DOWNLOADING'));
    const stop = control.watch();
    await vi.advanceTimersByTimeAsync(4_100);
    expect(calls).toEqual(['read', 'read', 'read']);
    stop();
    await vi.advanceTimersByTimeAsync(4_000);
    expect(calls).toHaveLength(3);
  });
});

describe('the download of the speech model (LIBM-003)', () => {
  function parts(inLibrary: boolean): { readonly parts: SpeechParts; readonly calls: string[] } {
    const calls: string[] = [];
    let address = inLibrary ? 'speech:int8' : null;
    return {
      calls,
      parts: {
        here: () => Promise.resolve({ ok: true, value: 'mac' }),
        copies: {
          list: () => Promise.resolve({ ok: true, value: [copyIn('VALIDATED', { place: { kind: 'MACHINE', id: 'other', name: 'other' } }), copyIn('QUEUED')] }),
          pull: (device, wanted) => {
            calls.push(`pull ${device} ${wanted}`);
            return Promise.resolve({ ok: true, value: copyIn('QUEUED') });
          },
          remove: () => Promise.resolve({ ok: true, value: null }),
        },
        variant: () => Promise.resolve({ ok: true, value: address }),
        add: () => {
          calls.push('add');
          address = 'speech:int8';
          return Promise.resolve({ ok: true, value: null });
        },
      },
    };
  }

  it('adds the model once and pulls it to this Mac only', async () => {
    const fresh = parts(false);
    await speechModelOf(fresh.parts).download('mac');
    expect(fresh.calls).toEqual(['add', 'pull mac speech:int8']);
    const known = parts(true);
    await speechModelOf(known.parts).download('mac');
    expect(known.calls).toEqual(['pull mac speech:int8']);
  });

  it('finds the copy of this Mac, not the one of a different machine', async () => {
    const found = await speechModelOf(parts(true).parts).find();
    expect(found.ok && found.value.copy?.state).toBe('QUEUED');
  });
});
