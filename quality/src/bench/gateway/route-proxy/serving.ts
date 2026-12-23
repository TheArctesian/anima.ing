// What each traffic command of the route proxy shares: the proxy in front of its stand-in hub for the time of a measurement, one public name,
// and the lines of its metrics.
import { summarise } from "../../samples.ts";
import type { Application } from "./applications.ts";
import { certifyOne, type Certified } from "./certificates.ts";
import { startHub, type StandInHub, type UdpStream } from "./hub.ts";
import { FIRST_NAME, REST_MS } from "./names.ts";
import { startRouteProxy, type RouteProxy } from "./program.ts";
import { trusting, type Visited } from "./visit.ts";

export interface Served {
  names: Certified[];
  application: Application;
  streams?: UdpStream[];
  settings?: Record<string, string>;
}

/** Starts the hub and the proxy, gives them to `measure` when the proxy serves, and stops both. */
export async function behindProxy<T>(tree: string, { names, application, streams, settings }: Served, measure: (hub: StandInHub, proxy: RouteProxy) => Promise<T>): Promise<T> {
  const hub = await startHub(names, application, streams);
  const proxy = await startRouteProxy(tree, hub, settings);
  try {
    await hub.tableGiven;
    await Bun.sleep(REST_MS + names.length);
    return await measure(hub, proxy);
  } finally {
    await proxy.stop();
    hub.stop();
  }
}

/** One public name with its certificate, for the table of the hub and for the client. */
export const onePublicName = (): Visited => trusting(certifyOne(FIRST_NAME));

/** Prints the median and the p95 of each list of milliseconds. */
export function printMetrics(all: Record<string, number[]>): void {
  for (const [name, samples] of Object.entries(all)) {
    const { median, p95 } = summarise(samples);
    console.log(`METRIC ${name} ${median.toFixed(3)} ms\nMETRIC ${name}_p95 ${p95.toFixed(3)} ms`);
  }
}
