import type { ReplyChartSelection, ReplyImageSelection } from '../../timeline/visual/selection';

export type VisualDraftSelection = ReplyImageSelection | ReplyChartSelection;

interface Destination {
  readonly lineage: string | null;
  readonly targetChild: string | null;
  readonly receiveHere: { addReply(selection: VisualDraftSelection): boolean } | undefined;
  readonly receiveBeside: { addParentReply(selection: VisualDraftSelection): boolean } | undefined;
}

/** An open inspector keeps its target. Closing or retargeting its draft invalidates the callback. */
export function bindVisualDestination(current: () => Destination): ((selection: VisualDraftSelection) => boolean) | undefined {
  const chosen = current();
  if (chosen.lineage === null) return undefined;
  if (chosen.targetChild === null ? chosen.receiveHere === undefined : chosen.receiveBeside === undefined) return undefined;
  return (selection) => {
    const now = current();
    if (selection.source.thread !== chosen.lineage || now.lineage !== chosen.lineage || now.targetChild !== chosen.targetChild) return false;
    if (chosen.targetChild !== null) {
      return chosen.receiveBeside === now.receiveBeside && chosen.receiveBeside?.addParentReply(selection) === true;
    }
    return chosen.receiveHere === now.receiveHere && chosen.receiveHere?.addReply(selection) === true;
  };
}

interface ScreenshotWriter {
  addDeviceScreenshot(target: string, file: File): string | null;
}

interface ScreenshotDraft {
  readonly parent: string | null;
  readonly child: string | null;
  readonly parentDraft: ScreenshotWriter | undefined;
  readonly childDraft: ScreenshotWriter | undefined;
}

export function bindScreenshotDraft(current: () => ScreenshotDraft) {
  const chosen = current();
  if (chosen.parent === null) return undefined;
  const thread = chosen.child ?? chosen.parent;
  const draft = chosen.child === null ? chosen.parentDraft : chosen.childDraft;
  if (thread === null || draft === undefined) return undefined;
  return {
    label: chosen.child === null ? 'Add screenshot to main draft' : 'Add screenshot to Side Chat draft',
    attach: (file: File): string | null => {
      const now = current();
      const openDraft = now.child === null ? now.parentDraft : now.childDraft;
      if (now.parent !== chosen.parent || now.child !== chosen.child || openDraft !== draft) {
        return 'The selected draft changed before the screenshot was ready.';
      }
      return draft.addDeviceScreenshot(thread, file);
    },
  };
}
