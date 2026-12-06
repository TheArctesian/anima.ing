/** The outcome of one explicitly requested local preview for its numeric loopback origin. */
export interface LocalPreviewObservation {
  readonly port: number;
  /** Only an embedded page can report that it connected. An OS browser launch has no connection receipt. */
  readonly phase: 'opened_externally' | 'connected' | 'failed';
}
