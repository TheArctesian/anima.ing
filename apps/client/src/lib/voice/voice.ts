import type { KeyProblem, TalkKey, VoiceProblem, VoiceStatus } from '$lib/desktop/voice/shell';
import type { ModelCopy } from '$lib/model-copies/api';

/** The speech model that the operator approved, as the person sees it before the download (VOC-022). */
export const SPEECH_SOURCE = 'csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8';
export const SPEECH_WORDS = 'Parakeet by NVIDIA, from Hugging Face, 672 MB, licence CC-BY-4.0.';

export const KEYS: readonly { readonly value: TalkKey; readonly label: string }[] = [
  { value: 'option_space', label: '⌥ Space' },
  { value: 'right_command', label: 'Right ⌘' },
  { value: 'f5', label: 'F5' },
];

export const keyLabel = (key: TalkKey): string => KEYS.find(({ value }) => value === key)?.label ?? '';

/** Where the speech model of this Mac is. */
export type Hearing =
  | { readonly kind: 'none' }
  | { readonly kind: 'moving'; readonly words: string; readonly part: number }
  | { readonly kind: 'ready' }
  | { readonly kind: 'failed'; readonly reason: string };

type SpeechCopy = Pick<ModelCopy, 'state' | 'progress' | 'reason'>;

export function hearingOf(copy: SpeechCopy | null): Hearing {
  switch (copy?.state) {
    case undefined:
      return { kind: 'none' };
    case 'QUEUED':
      return { kind: 'moving', words: 'Waiting to download', part: 0 };
    case 'DOWNLOADING': {
      const part = copy?.progress == null || copy.progress.totalBytes === 0 ? 0 : copy.progress.bytes / copy.progress.totalBytes;
      return { kind: 'moving', words: `Downloading, ${String(Math.floor(part * 100))}%`, part };
    }
    case 'REMOVING':
      return { kind: 'moving', words: 'Removing', part: 0 };
    case 'FAILED':
      return { kind: 'failed', reason: copy?.reason ?? 'The download did not complete.' };
    case 'DOWNLOADED':
    case 'VALIDATING':
    case 'VALIDATED':
      return { kind: 'ready' };
  }
}

export const canTurnOn = (status: VoiceStatus | null, hearing: Hearing): boolean =>
  status?.models != null && status.microphone === 'allowed' && hearing.kind === 'ready';

export function keyProblemText(problem: KeyProblem, key: TalkKey): string {
  return problem === 'taken'
    ? `A different app uses ${keyLabel(key)}. Choose another key.`
    : `macOS must allow Accessibility before Anima can use ${keyLabel(key)}.`;
}

/** Why the key gives no words now, or null when it does. */
export function notHearing(status: VoiceStatus): string | null {
  if (status.keyProblem !== null) return keyProblemText(status.keyProblem, status.key);
  if (status.microphone !== 'allowed') return 'The microphone is off for Anima.';
  if (status.models === null) return PROBLEMS.daemon;
  if (status.models.speech.state === 'loading') return 'The speech model is loading.';
  return status.models.speech.state === 'ready' ? null : 'The speech model is not running.';
}

const PROBLEMS: Record<VoiceProblem, string> = {
  caller: 'This window cannot change voice control.',
  no_microphone_program: 'This build of Anima cannot use the microphone.',
  microphone_program: 'The microphone program did not start.',
  microphone_off: 'The microphone is off for Anima.',
  no_microphone: 'The microphone did not open.',
  daemon: 'The daemon of this Mac is missing or too old for voice control. Update it first.',
  models: 'The speech model did not turn on or off.',
  save: 'The choice was not saved.',
  settings: 'System Settings did not open.',
  failed: 'Voice control did not answer.',
};

export const problemText = (problem: VoiceProblem): string => PROBLEMS[problem];
