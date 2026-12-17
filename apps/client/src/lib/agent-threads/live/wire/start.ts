import type { Program } from '../../thread';
import type { Effort, Mode } from '../run';

/** The person starts a thread of `program` in `folder` with its first prompt. */
export interface StartAction {
  readonly call: 'start';
  readonly program: Program;
  readonly provider_address?: { readonly local: { readonly origin: string; readonly model: string } };
  readonly folder: string;
  readonly mode: Mode;
  readonly model: string | null;
  readonly effort: Effort | null;
  readonly speed?: string;
  readonly prompt: string;
  /** Staged files for the first prompt, scoped to this draft (TH111). */
  readonly draft?: string;
  readonly attachments?: readonly string[];
  /** The copy of the program to run; only a copy that the runner finds is taken (TH97). */
  readonly program_path?: string;
  /** The account profile (R-784); none is the program's default, and an unknown one refuses the start. */
  readonly profile?: string;
}
