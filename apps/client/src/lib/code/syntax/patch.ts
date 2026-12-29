/** Treat plain fences as patches only when they have a unified diff header. */
export function isPatch(text: string, language: string): boolean {
  return /^(diff|patch|udiff|unified-diff)$/i.test(language)
    || (!language && /^(?:[ \t]*\r?\n)*(?:diff --git |@@ -\d|--- [^\n]+\n\+\+\+ )/.test(text));
}

function lengths(header: string): [number, number] {
  const range = /^@@ -\d+(?:,(\d+))? \+\d+(?:,(\d+))? @@/.exec(header);
  // In incomplete or non-unified hunks, keep treating signs as source until the next explicit header.
  if (!range) return [Infinity, Infinity];
  return [Number(range[1] ?? 1), Number(range[2] ?? 1)];
}

/** Paired signs can also be source, so only look for file headers after both ranges end. */
export function patchLines(text: string) {
  let before = 0;
  let after = 0;
  let secondHeader = -1;
  const rows = text.split('\n');
  return rows.map((content, index) => {
    if (content.startsWith('diff --git ')) [before, after] = [0, 0];
    if (content.startsWith('@@')) {
      [before, after] = lengths(content);
      return { content, kind: 'hunk' };
    }
    if (index === secondHeader) return { content, kind: 'file' };
    if (!before && !after && content.startsWith('--- ') && rows[index + 1]?.startsWith('+++ ')) {
      secondHeader = index + 1;
      return { content, kind: 'file' };
    }
    if (content.startsWith('-')) {
      before = Math.max(0, before - 1);
      return { content, kind: 'removed' };
    }
    if (content.startsWith('+')) {
      after = Math.max(0, after - 1);
      return { content, kind: 'added' };
    }
    // Context counts on both sides, even when a blank line loses its prefix. A no-newline marker counts on neither.
    if (content.startsWith(' ') || content === '' || content === '\r') {
      before = Math.max(0, before - 1);
      after = Math.max(0, after - 1);
    }
    return { content, kind: '' };
  });
}
