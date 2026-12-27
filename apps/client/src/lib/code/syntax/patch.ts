/** Treat plain fences as patches only when they have a unified diff header. */
export function isPatch(text: string, language: string): boolean {
  return /^(diff|patch|udiff|unified-diff)$/i.test(language)
    || (!language && /^(?:diff --git |@@ -\d|--- [^\n]+\n\+\+\+ )/.test(text));
}

export function patchLines(text: string) {
  let hunk = false;
  const rows = text.split('\n');
  return rows.map((content, index) => {
    if (content.startsWith('diff --git ')) hunk = false;
    if (content.startsWith('@@')) hunk = true;
    // A deleted line can itself begin with "--". Only paired file headers identify a new file.
    const header = (content.startsWith('--- ') && rows[index + 1]?.startsWith('+++ '))
      || (content.startsWith('+++ ') && rows[index - 1]?.startsWith('--- '));
    if (!hunk && header) return { content, kind: 'file' };
    if (content.startsWith('+')) return { content, kind: 'added' };
    if (content.startsWith('-')) return { content, kind: 'removed' };
    if (content.startsWith('@@')) return { content, kind: 'hunk' };
    return { content, kind: '' };
  });
}
