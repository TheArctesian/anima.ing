// S37: from the click on a machine in Hosting to its page with the workloads, the charts of the last hour and the compute policy, then to its thresholds.
import type { Answers } from "../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import { NOTE, ROW, hostingAnswers, prefixOf } from "./fleet.ts";
import { storageAnswers } from "./storage.ts";

const WINDOW_MINUTES = 5;

function rule(metric: string, at: number): Record<string, unknown> {
  const now = new Date().toISOString();
  return {
    id: `00000000-0000-7000-8000-00000000000${at}`, revision: `00000000-0000-7000-8000-00000000001${at}`, metric, thresholdBasisPoints: 9000, muteUntil: null,
    deliveryMuted: false, incident: null,
    evidence: { state: "BELOW", windowEnd: now, observedAt: now, expectedSlots: WINDOW_MINUTES, observedSlots: WINDOW_MINUTES, minuteMeansPercent: [41, 43, 40, 44, 42] },
  };
}

const RULES = [rule("CPU", 1), rule("MEMORY", 2)];
const answers = (): Answers => ({ ...hostingAnswers(true), ...storageAnswers(), DeviceThresholdMachineAlerts: () => ({ deviceThresholdAlerts: RULES }) });

/** Each section has its number, and the charts and the policy have their values. */
const COMPLETE = `() => {
  const counts = [...document.querySelectorAll('nav[aria-labelledby="machine-workloads"] strong')];
  return counts.length === 4 && counts.every((one) => /^\\d+$/.test(one.textContent)) &&
    document.querySelector('.metrics .tiles svg') !== null && document.querySelector('.policy dl') !== null;
}`;

const machineWalk = (): Walk => ({
  metric: "s37-hosting-machine",
  path: "/hosting",
  ready: ROW,
  answers: answers(),
  steps: [
    { name: "machine_open", before: clicks(`${ROW} button[aria-label^="${prefixOf(0)}project-0 on "]`), act: clicks('.facts a[href^="/hosting/machines/"]'), from: "clicked", shown: COMPLETE },
    { name: "thresholds_open", act: clicks('.thresholds button.disclosure'), from: "clicked", shown: `() => document.querySelectorAll('.thresholds article').length === ${RULES.length}` },
  ],
  notes: [NOTE, "the list of machines keeps all devices of the fleet, of which only those machines have SSH", "the harness answers the thresholds too: the fleet has none"],
});

export const s37HostingMachine = walkCommand(18477, machineWalk);
