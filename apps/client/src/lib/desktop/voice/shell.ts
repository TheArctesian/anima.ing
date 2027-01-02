import { invoke, isTauri } from '@tauri-apps/api/core';

/** The key that the person holds (VOC-001). */
export type TalkKey = 'option_space' | 'right_command' | 'f5';
export type KeyProblem = 'taken' | 'accessibility';
/** `unavailable`: this build carries no microphone program, or it did not start. */
export type Microphone = 'not_asked' | 'restricted' | 'denied' | 'allowed' | 'unavailable';
export type Pane = 'microphone' | 'accessibility';

export interface VoiceModel {
  readonly copy: string | null;
  readonly state: string;
  readonly reason: string | null;
}

export interface VoiceModels {
  readonly on: boolean;
  readonly speech: VoiceModel;
}

export interface VoiceStatus {
  readonly talk: boolean;
  readonly key: TalkKey;
  readonly keyProblem: KeyProblem | null;
  readonly microphone: Microphone;
  readonly accessibility: boolean;
  /** `null` when this Mac has no daemon, or one from before voice models. */
  readonly models: VoiceModels | null;
}

const PROBLEMS = ['caller', 'no_microphone_program', 'microphone_program', 'microphone_off', 'no_microphone', 'daemon', 'models', 'save', 'settings'] as const;
/** The codes of the shell. Any other answer is `failed`. */
export type VoiceProblem = (typeof PROBLEMS)[number] | 'failed';

export type VoiceResult = { readonly ok: true; readonly status: VoiceStatus } | { readonly ok: false; readonly problem: VoiceProblem };

export interface VoiceShell {
  readonly read: () => Promise<VoiceResult>;
  /** macOS asks the person, one time only. */
  readonly askMicrophone: () => Promise<VoiceResult>;
  /** The daemon keeps this copy of the speech model loaded. */
  readonly speechOn: (copy: string) => Promise<VoiceResult>;
  readonly talk: (talk: boolean, key: TalkKey) => Promise<VoiceResult>;
  /** Ends the listening when it runs, and keeps the key (EXT-025). Null when that is done. */
  readonly off: () => Promise<VoiceProblem | null>;
  /** Null when the pane opened. */
  readonly openSettings: (pane: Pane) => Promise<VoiceProblem | null>;
}

function problemOf(reason: unknown): VoiceProblem {
  const code = typeof reason === 'object' && reason !== null && 'code' in reason ? reason.code : undefined;
  return PROBLEMS.find((problem) => problem === code) ?? 'failed';
}

async function call(command: string, args?: Record<string, unknown>): Promise<VoiceResult> {
  if (!isTauri()) return { ok: false, problem: 'failed' };
  try {
    return { ok: true, status: await invoke<VoiceStatus>(command, args) };
  } catch (reason) {
    return { ok: false, problem: problemOf(reason) };
  }
}

async function told(command: string, args?: Record<string, unknown>): Promise<VoiceProblem | null> {
  if (!isTauri()) return 'failed';
  try {
    await invoke(command, args);
    return null;
  } catch (reason) {
    return problemOf(reason);
  }
}

export const desktopVoiceShell: VoiceShell = {
  read: () => call('voice_read'),
  askMicrophone: () => call('voice_microphone_ask'),
  speechOn: (copy) => call('voice_speech_on', { copy }),
  talk: (talk, key) => call('voice_talk', { choice: { talk, key } }),
  off: () => told('voice_off'),
  openSettings: (pane) => told('voice_settings_open', { pane }),
};
