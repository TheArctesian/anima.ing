/*
 * The one state of two-drive protection, from the last reading of the drives and the job of now. The reading
 * can be hours old or from before a restart, so how the server started and what the job does count first.
 */
window.AnimaTwoDrivesState = (() => {
  const SMALLEST = 32 * 1024 ** 3;
  /** From these steps on the new drive is in use, so the work can go on without erasing again. */
  const LATER = ['balancing', 'checking', 'copying-boot', 'finishing'];

  const system = report => (report?.drives ?? []).filter(drive => drive.role === 'system');
  const unused = report => (report?.drives ?? []).filter(drive => drive.role === 'unused');
  const lost = report => (report?.drives ?? []).find(drive => drive.role === 'missing' && drive.ofSystem);
  const newer = (at, than) => new Date(at) > new Date(than ?? 0);

  /** The reading is from before the server started on one drive, or from before the work ended. */
  function outdated(report, {operation, start}) {
    if (!report) return false;
    if (operation?.endedAt && newer(operation.endedAt, report.readAt)) return true;
    return start === 'alone' && !operationActive(operation) && report.protection?.state !== 'degraded';
  }
  const operationActive = operation => Boolean(operation) && !operation.endedAt;

  function working(operation) {
    return {state: {protect: 'working', replace: 'repairing'}[operation.kind] ?? 'comparing', operation};
  }

  function failed(operation, report) {
    const {text, next} = AnimaDriveWords.failure(operation.error.code);
    // Work that stopped before the new drive was in use needs a new choice. A comparison has no such step.
    const early = operation.kind !== 'check' && !LATER.includes(operation.phase);
    return {state: 'failed', operation, text, next: next === 'again' && early ? 'choose' : next, missing: lost(report)};
  }

  function alone(report) {
    const missing = lost(report);
    const back = missing?.serial ? unused(report).find(drive => drive.serial === missing.serial) : undefined;
    return {state: back ? 'returned' : 'alone', missing, back};
  }

  function off(report) {
    const spare = unused(report);
    if (!spare.length) return {state: 'single'};
    const fits = spare.filter(drive => drive.bytes >= SMALLEST && drive.serial && drive.health !== 'replace');
    return fits.length ? {state: 'ready', spare: fits} : {state: 'off', spare};
  }

  /** The server takes no writes until a restart. A reading from after the repair knows better than its error. */
  function readOnly(report, operation) {
    const {code, message} = operation?.error ?? {};
    const late = code === 'server-read-only' && newer(operation.endedAt, report?.readAt);
    if (!report?.readOnly && !late) return undefined;
    return {state: 'readOnly', first: code === 'old-drive-needed',
      repair: code === 'server-read-only' && operation.kind === 'replace' && String(message).startsWith(AnimaDriveWords.readOnly.sign)};
  }

  function find(report, job) {
    const {operation, start} = job;
    const stuck = readOnly(report, operation);
    if (stuck) return stuck;
    if (operationActive(operation)) return working(operation);
    const cover = report?.protection?.state;
    const one = start === 'alone' || (cover === 'degraded' && lost(report));
    if (operation?.error) {
      const problem = failed(operation, report);
      // A drive that went away later is the newer problem, and no work can go on without it.
      if (!(one && problem.next === 'again')) return problem;
    }
    if (one) return alone(report);
    if (operation?.endedAt && outdated(report, job)) return {state: 'protected'};
    return ({
      none: () => off(report), protected: () => ({state: 'protected'}), degraded: () => ({state: 'differ'}),
      repairing: () => ({state: 'comparing'}), converting: () => ({state: 'unfinished'}),
    }[cover] ?? (() => ({state: report ? 'unknown' : 'unread'})))();
  }

  /** What a failed drive costs in this state: the key of `risk` in drives.js. */
  function cover(found) {
    if (found.state === 'failed') return found.missing ? 'degraded' : found.operation.kind === 'protect' ? 'converting' : 'differ';
    return {readOnly: 'readOnly', working: 'converting', unfinished: 'converting', alone: 'degraded', returned: 'degraded', repairing: 'refilling',
      comparing: 'comparing', differ: 'differ', protected: 'protected'}[found.state];
  }

  return {find, cover, outdated, active: operationActive, system, unused};
})();
