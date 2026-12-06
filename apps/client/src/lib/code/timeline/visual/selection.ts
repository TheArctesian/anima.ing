import type { ChartSelection, ReplyChart } from './chart/chart';
import type { DiagramLayout } from './diagram/diagram';
import type { ReplyImages } from './images';
import type { ImageRegion } from './crop/region';

interface ReplySource {
  readonly thread: string;
  readonly reply: string;
}

export interface ReplyImageSelection {
  readonly kind: 'reply-image';
  readonly label: string;
  readonly image: { readonly mime: 'image/png'; readonly dataUrl: string };
  readonly source: ReplySource;
  readonly region?: ImageRegion;
}

export interface ReplyChartSelection {
  readonly kind: 'reply-chart';
  readonly label: string;
  readonly selection: ChartSelection;
  readonly source: ReplySource;
}

export interface ReplySelectionHost {
  readonly thread: string;
  readonly parentDraft?: boolean;
  readonly canSelect?: (reply: string) => boolean;
  readonly onSelection?: ((selection: ReplyImageSelection) => boolean) | undefined;
  readonly onChartSelection?: ((selection: ReplyChartSelection) => boolean) | undefined;
}

interface Inspection {
  readonly trigger: HTMLButtonElement;
  readonly reply: string;
  readonly selection?: ReplySelectionHost | undefined;
}

export type ImageInspection = Inspection & { readonly kind: 'image'; readonly presentation: ReplyImages; readonly imageIndex: number };
export type ChartOrDiagramInspection = Inspection & (
  | { readonly kind: 'chart'; readonly chart: ReplyChart }
  | { readonly kind: 'diagram'; readonly layout: DiagramLayout; readonly source: string }
);
export type ReplyInspection = ImageInspection | ChartOrDiagramInspection;

export interface VisualReply {
  readonly reply: string;
  readonly inspect: (opened: ReplyInspection) => void;
  readonly selection?: ReplySelectionHost | undefined;
}

export function addChartPoints(reply: string, host: ReplySelectionHost | undefined, selection: ChartSelection): boolean {
  return host?.onChartSelection?.({
    kind: 'reply-chart', label: selection.title, selection, source: { thread: host.thread, reply },
  }) ?? false;
}
