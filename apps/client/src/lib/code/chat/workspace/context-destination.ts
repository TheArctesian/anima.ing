import type { AddDraftContext, DraftContext } from '../../composer/context/context';

interface Destinations {
  readonly thread: string | null;
  readonly child: string | undefined;
  readonly main: { addContext: AddDraftContext } | undefined;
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
    addSideWorkspaceContext(child: string, thread: string, context: DraftContext): boolean {
      const { thread: owner, child: active, side } = current();
      return owner === thread && active === child && side?.addWorkspaceContext(context) === true;
    },
  };
}
