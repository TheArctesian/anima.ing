/* The words of the shared folders and of the copies from an old drive or server. */
window.AnimaFolderWords = (() => {
  const {dated, when} = AnimaBackupWords;
  const NEARLY = 0.9;
  /** Where a path has its last part, and what is above it. Paths are relative and "" is the top. */
  const join = (path, name) => path ? `${path}/${name}` : name;
  const above = path => path.slice(0, Math.max(0, path.lastIndexOf('/')));
  const last = path => path.slice(path.lastIndexOf('/') + 1);
  const inside = (path, top) => path !== top && (top === '' || path.startsWith(`${top}/`));

  const MARKS = /\\|[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]|^ | $|(?<= ) /gu;
  const written = {'\\': '\\\\', '\n': '\\n', '\r': '\\r', '\t': '\\t'};
  /** U+200D joins two pictures to one, and there it changes what a person sees. */
  const joins = (name, index) => name[index] === '\u200d' && /\p{Extended_Pictographic}\p{M}*\p{Emoji_Modifier}?$/u.test(name.slice(0, index)) && /^\p{Extended_Pictographic}/u.test(name.slice(index + 1));
  /**
   * A name or a path as a person sees and types it. A mark that has no look of its own is written out, and so is
   * a backslash, so that two different names never look the same.
   */
  const visible = path => String(path ?? '').split('/').map(name => name.replace(MARKS, (mark, index) =>
    joins(name, index) ? mark : written[mark] ?? `\\u{${mark.codePointAt(0).toString(16)}}`)).join('/');

  const several = (count, one, many) => `${count.toLocaleString()} ${count === 1 ? one : many}`;
  const at = (seconds, missing = 'time not known') => dated(seconds) ? when(seconds) : missing;
  /** "Made today, 03:15". A server that gives no time says nothing here. */
  const since = (word, seconds) => !Number.isFinite(seconds) ? '' : dated(seconds) ? `${word} ${when(seconds)}` : 'Time not known';

  /** The size of a folder: how much of its limit is used, as text and as a part of one. */
  function filled({usedBytes, limitBytes}, size) {
    const limit = Number.isFinite(limitBytes) ? size(limitBytes) : 'an unknown limit';
    if (!Number.isFinite(usedBytes)) return {text: `Used space not known · limit ${limit}`, part: null};
    const part = limitBytes > 0 ? Math.min(1, usedBytes / limitBytes) : null;
    return {text: `${AnimaBackupWords.amount(usedBytes, size)} of ${limit}${part >= NEARLY ? ' · nearly full' : ''}`, part, nearly: part >= NEARLY};
  }

  /** An older system gives no `lastPointAt`, so only the number is told. Null is a point whose time is not known. */
  function lastPoint({points, lastPointAt}) {
    if (points === 0) return 'No restore points';
    if (!Number.isSafeInteger(points)) return 'Restore points not known';
    return lastPointAt === undefined ? several(points, 'restore point', 'restore points') : `Last restore point: ${at(lastPointAt)}`;
  }

  return {join, above, last, inside, visible, several, at, since, filled, lastPoint};
})();
