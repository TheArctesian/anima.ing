import type { ChartSelection } from './chart/chart';
import type { Comparison } from './reply';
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
  readonly onSelection?: ((selection: ReplyImageSelection) => boolean) | undefined;
  readonly onChartSelection?: ((selection: ReplyChartSelection) => boolean) | undefined;
}

export interface ReplyInspection {
  readonly comparison: Extract<Comparison, { kind: 'images' }>;
  readonly side: 'before' | 'after';
  readonly trigger: HTMLButtonElement;
  readonly reply: string;
  readonly selection?: ReplySelectionHost | undefined;
}

export interface VisualReply {
  readonly reply: string;
  readonly inspect: (opened: ReplyInspection) => void;
  readonly selection?: ReplySelectionHost | undefined;
}
