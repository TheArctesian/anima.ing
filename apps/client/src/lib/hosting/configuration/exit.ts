import type { Policy, RecordVersion } from './declaration';

/** H139 and H140 describe the last verified declarations, independent of the local draft. */
export function exitPolicy(policy: Policy | null): string {
  if (policy === null) return 'No declaration';
  switch (policy.mode) {
    case 'NO': return 'No restart on exit';
    case 'ALWAYS': return 'Always restart on exit';
    case 'UNLESS_STOPPED': return 'Restart unless stopped';
    case 'ON_FAILURE':
      if (policy.failureLimit === null) return 'On failure (no limit declared)';
      if (policy.failureLimit === '0') return 'On failure (no retry limit)';
      if (policy.failureLimit === '1') return 'On failure (up to 1 retry)';
      return `On failure (up to ${policy.failureLimit} retries)`;
  }
}

export function exitSummary(services: RecordVersion['services']): string {
  const policies = services.map(({ restartPolicy }) => restartPolicy);
  if (policies.some((policy) => policy !== null && policy.mode !== 'NO')) {
    return 'At least one service may restart on exit under its recorded policy.';
  }
  if (policies.length > 0 && policies.every((policy) => policy?.mode === 'NO')) {
    return 'All recorded service policies disable restart on exit.';
  }
  return 'Unknown. No recorded policy confirms a restart on exit.';
}
