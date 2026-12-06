import type { IBuffer, IBufferLine } from '@xterm/xterm';

const MAX_WRAPPED_ROWS = 4;
const MAX_LINE_CHARS = 4096;

/** The complete logical line before an xterm line feed, including bounded wrapped rows. */
export function renderedLine(buffer: IBuffer): string | undefined {
  if (buffer.type !== 'normal') return undefined;
  let index = buffer.baseY + buffer.cursorY - 1;
  let row: IBufferLine | undefined = buffer.getLine(index);
  if (row === undefined) return undefined;
  let text = row.translateToString(true);
  for (let rows = 1; row.isWrapped && rows < MAX_WRAPPED_ROWS; rows += 1) {
    row = buffer.getLine(--index);
    if (row === undefined) return undefined;
    text = row.translateToString() + text;
  }
  return row.isWrapped || text.length > MAX_LINE_CHARS ? undefined : text;
}
