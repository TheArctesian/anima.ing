import type { Review, SavedProof } from './api';

export function sameTarget(request: Review, route: SavedProof): boolean {
  return request.routeId === route.id
    && request.name === route.name
    && request.kind === route.kind
    && request.access === route.access
    && request.applicationId === route.applicationId
    && request.deviceId === route.deviceId
    && request.port === route.port
    && request.listenPort === route.listenPort
    && request.protocol === route.protocol;
}

export function statusOf(request: Review): string {
  switch (request.state) {
    case 'CHECKING': return 'DNS check in progress';
    case 'CHECKED': return 'DNS check completed';
    case 'EXPIRED': return 'Review expired';
    case 'NOT_APPLIED': return 'Route changed before the result could be saved';
    case 'INDETERMINATE': return 'No observation was committed';
    default:
      switch (request.blocker) {
        case 'HOSTED_APPROVAL_UNAVAILABLE': return 'Hosted approval unavailable';
        case 'DNS_POLICY_UNAVAILABLE': return 'Public DNS policy unavailable';
        case 'REVIEW_STALE': return 'Route changed since preparation';
        default: return 'Awaiting your approval';
      }
  }
}

export function nextStep(wait: NonNullable<Review['receipt']>['waitsFor']): string {
  switch (wait) {
    case 'PROOF': return 'Waiting for ownership proof';
    case 'MACHINE_CONSENT': return 'Waiting for machine consent';
    case 'APPLICATION_RECORD': return 'Waiting for the trusted application record';
    case 'CERTIFICATE': return 'Waiting for a certificate';
    default: return 'The Hub reported no blocker at the time of the check';
  }
}

export const proofWords = { WAITING: 'Waiting for proof', PROVEN: 'Proven', LOST: 'Proof lost' };
export const routeKinds = { WEB: 'Web', REDIRECT: 'Redirect', TCP_STREAM: 'TCP stream', UDP_STREAM: 'UDP stream' };
