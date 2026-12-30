import { OnScreen } from './on-screen.svelte';

/** A button on a notice. */
export interface NoticeAction {
  readonly label: string;
  readonly run: () => void;
}

/** Fixed text only; it never holds text from the device or the clipboard (LOG-007). */
export interface NoticeMessage {
  readonly title: string;
  readonly line?: string;
  readonly action?: NoticeAction;
}

/** The last message of one session, with at most one button (TRL-039). */
export class SessionNotice {
  message: NoticeMessage | undefined = $state.raw();

  readonly show = (message: NoticeMessage): void => {
    this.message = message;
  };

  /** Removes the message if it still offers `action`; a different message stays. */
  readonly retract = (action: NoticeAction): void => {
    if (this.message?.action === action) this.dismiss();
  };

  readonly dismiss = (): void => {
    this.message = undefined;
  };
}

export const noticeOnScreen = new OnScreen<SessionNotice>();
