import { expect, it } from 'vitest';
import { container } from '$lib/containers/containers.fixture';
import { publishedPort, routeTargets } from '../targets';

it('H6: a published port of Docker gives the port on the machine; an exposed one gives none', () => {
  expect(publishedPort('0.0.0.0:8080->80/tcp')).toEqual({ port: 8080, transport: 'tcp' });
  expect(publishedPort('[::]:51820->51820/udp')).toEqual({ port: 51820, transport: 'udp' });
  expect(publishedPort('80/tcp')).toBeNull();
});

it('H21: a target is an application that Anima installed on one machine, with its published ports once each', () => {
  const targets = routeTargets([
    {
      id: 'device-nas',
      name: 'nas',
      containers: [
        container({ managedApplicationId: 'app-wiki', composeProject: 'wiki', name: 'wiki-web-1', ports: ['0.0.0.0:3000->3000/tcp', '[::]:3000->3000/tcp'] }),
        container({ managedApplicationId: 'app-wiki', composeProject: 'wiki', name: 'wiki-db-1', ports: ['5432/tcp'] }),
        container({ managedApplicationId: null, composeProject: 'other', name: 'other-1', ports: ['0.0.0.0:9000->9000/tcp'] }),
      ],
    },
  ]);
  expect(targets).toEqual([{ key: 'app-wiki@device-nas', applicationId: 'app-wiki', deviceId: 'device-nas', machine: 'nas', name: 'wiki', ports: [{ port: 3000, transport: 'tcp' }] }]);
});
