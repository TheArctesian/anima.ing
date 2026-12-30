/* The words of the shared folders and of the copies from an old drive or server. */
window.AnimaFolderWords = (() => {
  const {when} = AnimaBackupWords;
  const NEARLY = 0.9;
  /** Where a path has its last part, and what is above it. Paths are relative and "" is the top. */
  const join = (path, name) => path ? `${path}/${name}` : name;
  const above = path => path.slice(0, Math.max(0, path.lastIndexOf('/')));
  const last = path => path.slice(path.lastIndexOf('/') + 1);
  const inside = (path, top) => path !== top && (top === '' || path.startsWith(`${top}/`));

  const several = (count, one, many) => `${count.toLocaleString()} ${count === 1 ? one : many}`;
  const at = (seconds, missing = 'time not known') => Number.isFinite(seconds) ? when(seconds) : missing;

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

  return {join, above, last, inside, several, at, filled, lastPoint};
})();
