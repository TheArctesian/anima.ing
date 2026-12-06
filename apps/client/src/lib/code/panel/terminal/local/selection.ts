export const MAX_SELECTION_CHARS = 4000;

/** A draft quotes rendered output, retaining line breaks but making hidden controls visible. */
export function terminalExcerpt(raw: string): string | null {
  const text = raw.replaceAll(/\r\n?|[\u2028\u2029]/g, '\n').replaceAll(/[\p{Cc}\p{Cf}]/gu, (character) => (
    character === '\n' || character === '\t' ? character : '\uFFFD'
  ));
  return text.trim() === '' ? null : text;
}
