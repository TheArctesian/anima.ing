import type { Machine, Rollout } from '../api';
import { plural } from '../words';
import { offerFor } from '../start/offer';

/** What the navigation banner says (UPD-004, U7 of daemon-and-hub-update-plan.md). */
export interface BannerLine {
  readonly version: string;
  readonly text: string;
}

/** Only while no rollout is open and a machine shows "Update available"; a person's close hides one version only. */
export function bannerLine(machines: readonly Machine[], rollout: Rollout | null, closedFor: string | null): BannerLine | null {
  const offer = offerFor(machines, rollout);
  if (offer === null || offer.version === closedFor) return null;
  return { version: offer.version, text: `Anima ${offer.version} is available for ${plural(offer.takers.length, 'machine', 'machines')}` };
}
