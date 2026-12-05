import type { Container } from '$lib/containers/api';

export type Transport = 'tcp' | 'udp';

/** One port that Docker published on the machine for an application that Anima installed (task H6). */
export interface RecordedPort {
  readonly port: number;
  readonly transport: Transport;
}

/** An application that a route may go to: one install on one machine, with the ports that it publishes. */
export interface RouteTarget {
  /** Unique in the list: the application and the machine. */
  readonly key: string;
  readonly applicationId: string;
  readonly deviceId: string;
  readonly machine: string;
  readonly name: string;
  readonly ports: readonly RecordedPort[];
}

export interface MachineContainers {
  readonly id: string;
  readonly name: string;
  readonly containers: readonly Container[];
}

// Docker writes a published port as `0.0.0.0:8080->80/tcp` or `[::]:8080->80/tcp`; an exposed one as `80/tcp`.
const PUBLISHED = /:(\d+)->\d+\/(tcp|udp)$/;

/** The port on the machine of one port text of Docker, or null when the port is only exposed. */
export function publishedPort(text: string): RecordedPort | null {
  const found = PUBLISHED.exec(text.trim());
  if (found === null) return null;
  return { port: Number(found[1]), transport: found[2] === 'udp' ? 'udp' : 'tcp' };
}

function samePort(a: RecordedPort, b: RecordedPort): boolean {
  return a.port === b.port && a.transport === b.transport;
}

function addPorts(into: RecordedPort[], texts: readonly string[]): void {
  for (const text of texts) {
    const port = publishedPort(text);
    if (port !== null && !into.some((each) => samePort(each, port))) into.push(port);
  }
}

/** The applications that Anima installed on each machine, by name, with their published ports in order. */
export function routeTargets(machines: readonly MachineContainers[]): RouteTarget[] {
  const targets = new Map<string, { target: Omit<RouteTarget, 'ports'>; ports: RecordedPort[] }>();
  for (const machine of machines) {
    for (const container of machine.containers) {
      if (container.managedApplicationId === null) continue;
      const key = `${container.managedApplicationId}@${machine.id}`;
      const name = container.composeProject ?? container.name;
      const entry = targets.get(key) ?? { target: { key, applicationId: container.managedApplicationId, deviceId: machine.id, machine: machine.name, name }, ports: [] };
      addPorts(entry.ports, container.ports);
      targets.set(key, entry);
    }
  }
  return [...targets.values()]
    .map(({ target, ports }) => ({ ...target, ports: ports.sort((a, b) => a.port - b.port) }))
    .sort((a, b) => a.name.localeCompare(b.name) || a.machine.localeCompare(b.machine));
}
