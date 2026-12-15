// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { node, picture } from '$lib/vpn/vpn.fixture';
import { show, unmountPage } from '../harness/page.harness';
import { ID, OTHER_ID, answers } from '../page.fixture.svelte';

const showVpn = (vpn: unknown) => show(answers({ Vpn: { vpn } }));
const vpnCard = () => [...document.querySelectorAll('section')].find((one) => one.querySelector('h2')?.textContent.endsWith('VPN'));

it('VPN-005: the page reads the VPN with the device, once, and the Overview shows the card for this device\'s node', async () => {
  const mine = node({ address: '100.64.0.9', device: { id: ID, name: 'nas' } });
  const other = node({ name: 'other', address: '100.64.0.8', device: { id: OTHER_ID, name: 'other' } });
  const fake = await showVpn(picture({ nodes: [other, mine] }));
  expect(fake.requests.filter((request) => request.operation === 'DeviceOpen')).toHaveLength(1);
  expect(fake.requests.filter((request) => request.operation === 'Vpn')).toHaveLength(0);
  expect(fake.subscriptions.filter((request) => request.operation === 'VpnChanged')).toHaveLength(1);
  expect(vpnCard()?.textContent).toContain('100.64.0.9');
  expect(vpnCard()?.textContent).not.toContain('100.64.0.8');
});

it('MOT-007: the VPN card follows Metrics, so a late picture moves nothing above it', async () => {
  await showVpn(picture({ nodes: [node({ device: { id: ID, name: 'nas' } })] }));
  const metrics = document.querySelector('#overview-metrics')?.closest('section');
  const card = vpnCard();
  expect(metrics).toBeTruthy();
  expect(card).toBeTruthy();
  expect(metrics?.compareDocumentPosition(card as Node) ?? 0).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
});

it('VPN-005: a device with no node in the VPN picture, or no VPN status, shows no VPN card', async () => {
  await showVpn(picture({ nodes: [node({ device: { id: OTHER_ID, name: 'other' } })] }));
  expect(vpnCard()).toBeUndefined();
  await unmountPage();
  document.body.replaceChildren();
  await showVpn(null);
  expect(vpnCard()).toBeUndefined();
  expect(document.querySelector('h1')).not.toBeNull();
});
