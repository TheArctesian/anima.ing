import { advertisementGuidance } from '$lib/hosting/readiness/advertisement';
import { setupSteps, type SetupStep } from '$lib/hosting/readiness/steps';
import type { Plan } from './api';

/** One line of the Compose guidance of the Target plan: a setup step with its owner, or words. */
type GuideLine = { readonly step: SetupStep } | { readonly text: string };

/**
 * H224 and H227: each line of the Compose guidance of Hosting readiness, for the Target plan. The plan has no row of work
 * controls, so the note of the Hub work switch comes with the step of the Hub operator. With no guidance read, there is none.
 */
export function composeGuide(machineId: string, guidance: Plan['guidance'], advertised: Plan['composeAdvertisement']): readonly GuideLine[] {
  if (guidance === null) return [];
  const steps = setupSteps(machineId);
  const listed = advertised.state === 'observed' ? advertised.value : 'refused';
  return advertisementGuidance({ ...guidance, listed }).flatMap((line): GuideLine[] => {
    if (line.role === 'hub-switch') return [{ text: line.text }, { step: steps.hubWork }];
    return [line.role === 'machine-owner' ? { step: steps.compose } : { text: line.text }];
  });
}
