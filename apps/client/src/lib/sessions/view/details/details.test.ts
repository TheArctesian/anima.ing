import { expect, it } from 'vitest';
import { detailsText, type SessionFacts } from './details';

const AT = new Date('2026-12-18T10:20:30.000Z');
const FULL: SessionFacts = {
  protocol: 'RDP',
  gateway: 'anima',
  path: { kind: 'relayed', relay: 'Frankfurt 2' },
  numbers: { hubRoundTripMs: 41.6, deviceRoundTripMs: 88, processingLagMs: 3, framesPerSecond: 29.7, droppedFrames: 0, bytesPerSecond: 120_000 },
  ending: { reason: 'TIMEOUT', opened: true, text: 'The connection timed out.' },
  at: AT,
};

it('TRL-009: the details name the client, the protocol, the gateway, the path, the numbers, the end and the time', () => {
  expect(detailsText(FULL, '0.9.12')).toBe(
    [
      'Anima.ing session details',
      'Client: 0.9.12',
      'Protocol: RDP',
      "Gateway: Anima.ing's gateway",
      'Path: Relayed through Frankfurt 2',
      'Round trip to the hub: 42 ms',
      'Round trip to the device: 88 ms',
      'Processing lag: 3 ms',
      'Frames each second: 30',
      'Dropped frames: 0',
      'Bytes each second: 120000',
      'End: TIMEOUT. The connection timed out.',
      'Opened: Yes',
      'Time: 2026-12-18T10:20:30.000Z',
    ].join('\n'),
  );
});

it('TRL-009: each part that is not known reads "Unknown", and an open session says so', () => {
  const text = detailsText({ protocol: 'VNC', numbers: { hubRoundTripMs: 12 }, at: AT }, 'dev build');
  expect(text).toContain('Client: Unknown');
  expect(text).toContain('Gateway: Unknown');
  expect(text).toContain('Path: Unknown');
  expect(text).toContain('Round trip to the device: Unknown');
  expect(text).toContain('End: The session is open');
  expect(detailsText({ protocol: 'RDP', at: AT }, '1.0.0')).toContain('Session numbers: Not measured');
});

it('TRL-009: SSH has no gateway: the hub runs it', () => {
  expect(detailsText({ protocol: 'SSH', gateway: 'guacd', at: AT }, '1.0.0')).toContain('Gateway: None: the hub runs SSH');
});

it('LOG-007: the details never hold an address, a key, a token or text of the session', () => {
  const secrets = [
    '100.64.0.7',
    'fd7a:115c:a1e0::7',
    'relay.example.com',
    'https://hub.example.com/tunnel?token=abc',
    'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl',
    'eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2lnbmF0dXJl',
  ];
  const facts: SessionFacts = {
    ...FULL,
    path: { kind: 'relayed', relay: secrets[0] },
    ending: { reason: undefined, opened: true, text: 'Connection to the hub lost.' },
  };
  const texts = [detailsText(facts, '0.9.12'), ...secrets.map((relay) => detailsText({ ...FULL, path: { kind: 'relayed', relay } }, '0.9.12'))];
  for (const text of texts) {
    for (const secret of secrets) expect(text).not.toContain(secret);
    expect(text).not.toMatch(/\b\d{1,3}(\.\d{1,3}){3}\b/);
    expect(text).not.toMatch(/[0-9a-f]{1,4}(:[0-9a-f]{0,4}){3,}/i);
    expect(text).not.toMatch(/https?:|token=|wss?:/i);
    expect(text).toContain('Path: Relayed\n');
  }
  expect(detailsText(FULL, secrets[3] ?? '')).toContain('Client: Unknown');
});
