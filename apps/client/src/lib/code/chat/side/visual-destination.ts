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
