import type { Block } from '$lib/agent-threads/view/markdown';
import { chart, CHART_FENCE, type ParsedChart } from './chart/chart';
import { diagram, MERMAID_FENCE, type DiagramLayout } from './diagram/diagram';
import { imageReply, IMAGE_FENCES, type ImageReply } from './images';

const VISUAL_REPLIES_MAX = 6;

type VisualBlock = ImageReply | ParsedChart | { readonly kind: 'diagram'; readonly layout: DiagramLayout | null; readonly source: string };

const VISUAL_FENCES = [...IMAGE_FENCES, CHART_FENCE, MERMAID_FENCE];

export function visualReplies(blocks: readonly Block[], streaming: boolean): ReadonlyMap<number, VisualBlock> {
  const results = new Map<number, VisualBlock>();
  for (const [index, block] of blocks.entries()) {
    if (block.kind !== 'code' || !VISUAL_FENCES.includes(block.language)) continue;
    if (block.language === MERMAID_FENCE) {
      if (!streaming && results.size < VISUAL_REPLIES_MAX) {
        results.set(index, { kind: 'diagram', layout: diagram(block.text, block.unterminated !== true), source: block.text });
      }
      continue;
    }
    const reply = streaming ? { kind: 'waiting' } as const
      : results.size >= VISUAL_REPLIES_MAX ? { kind: 'unavailable', fallback: '' } as const
      : block.language === CHART_FENCE ? chart(block.text, block.unterminated !== true)
      : imageReply(block.language, block.text, block.unterminated !== true);
    results.set(index, reply);
  }
  return results;
}
