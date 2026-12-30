// S41: the page Routes of Hosting with 200 routes: its opening, a search and the choice of a route.
import type { Answers } from "../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import { INSPECTOR, ROW, hostingAnswers, sectionLink } from "./fleet.ts";

const ROUTES = 200;
const DAY_MS = 86_400_000;

interface Listed {
  devices: { edges: { node: { id: string } }[] };
}

/** One route in ten waits for its name, one in ten is a redirect, and the certificates end on different days. */
function routeOf(at: number, deviceId: string): Record<string, unknown> {
  const waits = at % 10 === 9;
  const redirect = at % 10 === 8;
  const number = String(at).padStart(3, "0");
  return {
    id: `00000000-0000-7000-8000-000000000${number}`, name: `route-${number}.example.test`, kind: redirect ? "REDIRECT" : "WEB", access: at % 3 === 0 ? "PUBLIC" : "PRIVATE",
    applicationId: `00000000-0000-7000-8000-000000001${number}`, deviceId, port: redirect ? null : 8000 + at, listenPort: null, protocol: null,
    redirectTo: redirect ? "https://route-000.example.test" : null, proof: waits ? "WAITING" : "PROVEN", failedReads: 0, proofRecordName: null, proofRecordValue: null,
    machineConsent: true, certificateNotAfter: waits ? null : new Date(Date.now() + ((at % 80) + 5) * DAY_MS).toISOString(), waitsFor: waits ? "PROOF" : null,
    checkedAt: "2026-12-01T08:00:00Z", requests: at * 1234, bytesIn: at * 1e5, bytesOut: at * 1e7, refused: 0, createdAt: "2026-11-18T08:00:00Z",
  };
}

const routesAnswers = (): Answers => ({
  ApplicationRoutes: async (_, real) => {
    const { devices } = (await real()) as unknown as Listed;
    return { devices, applicationRoutes: Array.from({ length: ROUTES }, (_unused, at) => routeOf(at, devices.edges[at % devices.edges.length]?.node.id ?? "")) };
  },
});

const LISTED = '.routes ul[aria-label="Routes"] button.row';
const rows = (count: number): string => `() => document.querySelectorAll('${LISTED}').length === ${count}`;

const routesWalk = (): Walk => ({
  metric: "s41-hosting-routes",
  path: "/hosting",
  ready: ROW,
  answers: { ...hostingAnswers(), ...routesAnswers() },
  steps: [
    { name: "routes_open", act: clicks(sectionLink("/hosting/routes")), from: "clicked", shown: rows(ROUTES) },
    { name: "routes_search", act: (page) => page.fill('.toolbar input[type="search"]', "route-01"), from: "typed", shown: rows(10) },
    { name: "route_choose", act: clicks(LISTED), from: "clicked", shown: `() => document.querySelector('${INSPECTOR}') !== null` },
  ],
  notes: [`${ROUTES} routes, answered by the harness from the devices of the hub: the hub's own read of them is not inside`],
});

export const s41HostingRoutes = walkCommand(18481, routesWalk);
