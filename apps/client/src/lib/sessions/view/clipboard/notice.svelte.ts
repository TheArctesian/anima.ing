/** A button on a notice. */
export interface NoticeAction {
  readonly label: string;
  readonly run: () => void;
}

/** The notice of the clipboard of a remote tab: one fixed text, and at most one button (TRL-039). */
export class ClipboardNotice {
  text: string | undefined = $state();
  action: NoticeAction | undefined = $state.raw();

  readonly show = (text: string, action?: NoticeAction): void => {
    this.text = text;
    this.action = action;
  };

  /** Removes the notice if it still shows `action`; a different notice stays. */
  readonly retract = (action: NoticeAction): void => {
    if (this.action === action) this.dismiss();
  };

  readonly dismiss = (): void => {
    this.text = undefined;
    this.action = undefined;
  };
}
