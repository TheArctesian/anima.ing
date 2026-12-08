import type { DraftContext } from '../../composer/context/context';

interface Destination {
  /** The thread of the chat column; `null` when no started thread is open. */
  readonly lineage: string | null;
  /** The Side Chat open beside it; `null` when none is. */
  readonly sideChild: string | null;
  readonly here: { addContext(thread: string, context: DraftContext): boolean } | undefined;
  readonly beside: { addWorkspaceContext(context: DraftContext): boolean } | undefined;
}

export interface ContextDestinations {
  /** A context of the workspace of `thread` goes to its composer when it came from that thread. */
  workspace(thread: string, context: DraftContext): boolean;
  /** A quoted turn of the open Side Chat goes to the composer of its parent `thread`. */
  sideReply(thread: string, context: DraftContext): boolean;
  /** A context of the workspace of `thread` goes to the composer of its open Side Chat `child`. */
  sideWorkspace(child: string, thread: string, context: DraftContext): boolean;
}

/** Each context reaches only the composer of the thread that is open when it arrives. */
export function contextDestinations(current: () => Destination): ContextDestinations {
  return {
    workspace(thread, context) {
      const now = current();
      return now.lineage === thread && context.sourceThread === thread && now.here?.addContext(thread, context) === true;
    },
    sideReply(thread, context) {
      const now = current();
      return now.lineage === thread && context.kind === 'quoted-turn' && now.sideChild !== null
        && context.sourceThread === now.sideChild && now.here?.addContext(thread, context) === true;
    },
    sideWorkspace(child, thread, context) {
      const now = current();
      return now.lineage === thread && now.sideChild === child && now.beside?.addWorkspaceContext(context) === true;
    },
  };
}
