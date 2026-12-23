// S27: from the click on the tab Checks to its rows, and from the click on a check to its last 100 heartbeats, their bar and their chart.
import { psql } from "../../postgres.ts";
import type { Stack } from "../stack.ts";
import { clicks, heaviest, tab, walkCommand, type Walk } from "./steps.ts";

const ROWS = '#device-panel-checks ul[aria-label="Checks"] button.name';
const HISTORY = 'section[aria-label^="Heartbeat history of"]';
/** `HISTORY_PAGE` of the client. */
const BEATS = 100;

function checksWalk(stack: Stack): Walk {
  const device = heaviest(stack);
  const checks = Number(psql(stack.hub.server, stack.hub.database, `SELECT count(*) FROM checks.checks WHERE device_id = '${device}';`));
  return {
    metric: "s27-checks-tab",
    path: `/devices/${device}`,
    steps: [
      { name: "checks_tab", act: clicks(tab("checks")), from: "clicked", shown: `() => document.querySelectorAll('${ROWS}').length === ${checks}` },
      {
        name: "check_history", act: clicks(ROWS), from: "clicked",
        shown: `() => document.querySelectorAll('${HISTORY} ol.beats time').length >= ${BEATS} && document.querySelector('${HISTORY} .bar .cell') !== null && document.querySelector('${HISTORY} svg polyline') !== null`,
      },
    ],
    notes: [`the device has ${checks} checks, which the Overview loaded before the click on the tab`],
  };
}

export const s27ChecksTab = walkCommand(18467, checksWalk);
