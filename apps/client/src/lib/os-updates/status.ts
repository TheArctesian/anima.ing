function object(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : {};
}

function text(value: unknown): string | null {
  return typeof value === 'string' ? value.slice(0, 512) : null;
}

function revision(value: unknown): string | null {
  return typeof value === 'string' && /^[a-f0-9]{64}$/.test(value) ? value : null;
}

export function updateStatus(value: unknown) {
  const state = object(value);
  const remote = object(state['remote']);
  const jobs = object(remote['jobs']);
  const result = object(remote['result']);
  const checked = object(result['value']);
  const operation = object(state['operation']);
  const review = object(state['review']);
  const window = object(state['activationWindow']);
  const windowPhase = text(window['phase']);
  const running = Object.values(jobs).some((job) => job === 'active' || job === 'activating');
  const failed = Object.values(jobs).some((job) => job === 'failed');
  const phase = text(state['phase']) ?? 'unknown';
  const bytes = operation['bytes'];
  const total = operation['totalBytes'];
  const progress = typeof bytes === 'number' && typeof total === 'number' && total > 0 ? Math.min(100, Math.max(0, bytes / total * 100)) : null;
  return {
    windowControl: state['windowControl'] === true,
    window: {
      phase: windowPhase, id: text(window['id']), reason: text(window['reason']), version: text(window['version']),
      start: seconds(window['startsAt']), end: seconds(window['endsAt']),
      pending: windowPhase === 'scheduled' || windowPhase === 'deferred',
      blocked: ['scheduled', 'deferred', 'dispatching', 'unavailable'].includes(windowPhase ?? ''),
    },
    phase,
    running,
    progress,
    installed: text(state['installedVersion']) ?? (phase === 'current' ? text(state['version']) : null),
    version: phase === 'staged' ? text(state['version']) : text(object(checked['release'])['version']) ?? text(state['version']),
    available: checked['available'] === true,
    rollback: typeof state['previous'] === 'string',
    previous: text(state['previous']),
    review: { activate: revision(review['activate']), rollback: revision(review['rollback']) },
    message: describe(phase, { operation, result, checked }, failed, running),
  };
}

function describe(phase: string, { operation, result, checked }: Record<'operation' | 'result' | 'checked', Record<string, unknown>>, failed: boolean, running: boolean): string {
  return operation['phase'] === 'interrupted' ? 'The update was interrupted. Check for updates to resume.' : text(result['error']) ?? (failed ? 'The update request failed. Refresh the status and retry.' : running ? 'Updating. You can leave this page; work continues on the device.' : phase === 'staged' ? 'Update downloaded and verified. Ready to restart.' : phase === 'booting' ? 'Restarting and checking the updated system.' : phase === 'current' ? 'The installed OS update passed its startup checks.' : phase === 'rolled-back' ? 'The previous OS was restored.' : checked['available'] === false ? 'The OS is up to date.' : 'Ready to check for updates.');
}

function seconds(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0 && value < 1e11 ? value : null;
}
