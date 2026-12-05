export const MAX_SELECTION_CHARS = 4000;

/** A draft quotes rendered output, retaining line breaks but making hidden controls visible. */
export function terminalContext(raw: string): string | null {
  const text = raw.replaceAll(/\r\n?|[\u2028\u2029]/g, '\n').replaceAll(/[\p{Cc}\p{Cf}]/gu, (character) => (
    character === '\n' || character === '\t' ? character : '\uFFFD'
  ));
  if (text.trim() === '') return null;
  const fence = '`'.repeat(Math.max(2, ...Array.from(text.matchAll(/`+/g), ([ticks]) => ticks.length)) + 1);
  return `Selected terminal output:\n${fence}text\n${text}\n${fence}`;
}
