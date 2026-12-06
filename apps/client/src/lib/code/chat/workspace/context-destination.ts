import type { AddDraftContext, DraftContext } from '../../composer/context/context';
import type { VisualDraftSelection } from '../side/visual-destination';

interface Destinations {
  readonly thread: string | null;
  readonly child: string | undefined;
  readonly main: { addContext: AddDraftContext; addReply: (selection: VisualDraftSelection, source: string) => boolean } | undefined;
  readonly side: { addWorkspaceContext: (context: DraftContext) => boolean } | undefined;
}

export function bindWorkspaceDestinations(current: () => Destinations) {
  return {
    addWorkspaceContext(thread: string, context: DraftContext): boolean {
      const { thread: owner, main } = current();
      return owner === thread && context.sourceThread === thread && main?.addContext(thread, context) === true;
    },
    addSideReplyToParent(thread: string, context: DraftContext): boolean {
      const { thread: owner, child, main } = current();
      return owner === thread && context.kind === 'quoted-turn' && context.sourceThread === child
        && main?.addContext(thread, context) === true;
    },
    addSideVisualToParent(thread: string, selection: VisualDraftSelection): boolean {
      const { thread: owner, child, main } = current();
      return owner === thread && child === selection.source.thread && main?.addReply(selection, child) === true;
    },
    addSideWorkspaceContext(child: string, thread: string, context: DraftContext): boolean {
      const { thread: owner, child: active, side } = current();
      return owner === thread && active === child && side?.addWorkspaceContext(context) === true;
    },
  };
}
