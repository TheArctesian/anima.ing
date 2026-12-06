import type { LinkedPullRequest } from '$lib/projects/work/linked-pull-request';

export function checkLabel(request: LinkedPullRequest): string {
  switch (request.checks?.state) {
    case 'FAILED': {
      const failed = request.checks.failed;
      return failed > 0 ? `${failed} ${failed === 1 ? 'check' : 'checks'} failed` : 'Checks failed';
    }
    case 'PENDING': return 'Checks running';
    case 'PASSED': return 'Passed';
    case 'NONE': return 'No checks';
    default: return 'Checks unavailable';
  }
}

export function checkCounts(request: LinkedPullRequest): string {
  const checks = request.checks;
  if (checks == null || checks.state === 'NONE') return checkLabel(request);
  return `${checks.passed} passed · ${checks.failed} failed · ${checks.pending} pending · ${checks.other} other${checks.partial ? ' · partial counts' : ''}`;
}
