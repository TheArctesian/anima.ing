import { DEFAULT_QUERY, type UsageQuery } from '../query';

/**
 * The Agent usage dialog: whether it is open and the choices it shows (AU-14). The choices outlive a closing, so
 * opening it again shows the last ones; a link that carries choices replaces them.
 */
export class UsageDialog {
  open = $state(false);
  query = $state<UsageQuery>(DEFAULT_QUERY);

  /** Opens the dialog; `query` is given by a link that names the choices (a thread's folder, the address of the page). */
  show(query?: UsageQuery): void {
    if (query !== undefined) this.query = query;
    this.open = true;
  }

  hide(): void {
    this.open = false;
  }

  choose(query: UsageQuery): void {
    this.query = query;
  }
}

/** The one dialog of the window, drawn by the shell. */
export const usageDialog = new UsageDialog();
