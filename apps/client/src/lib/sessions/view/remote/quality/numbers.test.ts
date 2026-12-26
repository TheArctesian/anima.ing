import { describe, expect, it } from 'vitest';
import { UNKNOWN_QUALITY, type QualityNumbers } from '../../../tunnel/quality/meter';
import type { SessionRoute } from '../../../quality/api';
import { NOT_MEASURED, NOTHING_SLOW, slowPart } from './slow';
import { qualityDetails, qualityLines, rateText } from './words';

const CALM: QualityNumbers = {
  hubRoundTripMs: 30,
  gatewayRoundTripMs: 32,
  processingLagMs: 4,
  framesPerSecond: 30,
  droppedFramesPerSecond: 0,
  bytesPerSecond: 250_000,
};

const RELAYED: SessionRoute = { deviceId: 'd-1', path: 'RELAYED', network: 'LINK', relay: 'fra', deviceRoundTripMs: undefined };

describe('the slow part (RA-067)', () => {
  it('RA-067: no number yet is not measured, and calm numbers name no slow part', () => {
    expect(slowPart(UNKNOWN_QUALITY, undefined)).toBe(NOT_MEASURED);
    expect(slowPart(CALM, undefined)).toBe(NOTHING_SLOW);
  });

  it('RA-067: each slow part is named, the network to the hub first', () => {
    expect(slowPart({ ...CALM, hubRoundTripMs: 120, processingLagMs: 300 }, undefined)).toBe('Slow network to the hub');
    expect(slowPart(CALM, { ...RELAYED, deviceRoundTripMs: 150 })).toBe('Slow network from the hub to the device, through a relay');
    expect(slowPart(CALM, { ...RELAYED, path: 'DIRECT', deviceRoundTripMs: 150 })).toBe('Slow network from the hub to the device');
    expect(slowPart({ ...CALM, gatewayRoundTripMs: 140 }, undefined)).toBe('Slow connection between the hub and its gateway');
    expect(slowPart({ ...CALM, processingLagMs: 100 }, undefined)).toBe('Slow drawing on this computer');
    expect(slowPart({ ...CALM, droppedFramesPerSecond: 5 }, undefined)).toBe('Slow drawing on this computer');
  });

  it('DRS-011: in a direct session no slow part is the hub', () => {
    const direct = { kind: 'direct' } as const;
    expect(slowPart({ ...CALM, hubRoundTripMs: 120 }, undefined, direct)).toBe('Slow network to the device');
    expect(slowPart({ ...CALM, gatewayRoundTripMs: 140 }, undefined, direct)).toBe('Slow gateway on the device');
  });

  it("RA-067: guacd's Unknown numbers do not make a part slow", () => {
    expect(slowPart({ ...CALM, gatewayRoundTripMs: undefined, processingLagMs: undefined }, undefined)).toBe(NOTHING_SLOW);
  });
});

describe('the numbers with their sources (RA-067)', () => {
  it('RA-067: each number names who measured it, and an unknown one says Unknown', () => {
    const lines = qualityLines({ ...CALM, gatewayRoundTripMs: undefined }, RELAYED);
    expect(lines.find((line) => line.label === 'Round trip to the hub')).toEqual({ label: 'Round trip to the hub', value: '30 ms', source: 'this computer' });
    expect(lines.find((line) => line.label === 'Round trip of the frames')?.value).toBe('Unknown');
    expect(lines.find((line) => line.label === 'Round trip to the device')?.value).toBe('Unknown');
    expect(lines.find((line) => line.label === 'Path from the hub')).toEqual({ label: 'Path from the hub', value: 'Relayed through fra', source: 'the link' });
  });

  it('TRL-009: the details are one line for each number, ready to copy', () => {
    const details = qualityDetails(CALM, undefined).split('\n');
    expect(details).toHaveLength(8);
    expect(details[0]).toBe('Round trip to the hub: 30 ms (this computer)');
    expect(details.at(-1)).toBe('Path from the hub: Unknown (the hub)');
  });

  it('DRS-011: a session through the hub says so, with the reason', () => {
    const [first] = qualityLines(CALM, RELAYED, { kind: 'hub', reason: 'NO_PATH' });
    expect(first).toEqual({ label: 'Connection', value: 'Through the hub', source: 'no direct network path' });
  });

  it('DRS-011: a direct session measures the device and has no line for the hub or its path', () => {
    const lines = qualityLines(CALM, RELAYED, { kind: 'direct' });
    expect(lines[0]).toEqual({ label: 'Connection', value: 'Direct', source: 'this computer to the device' });
    expect(lines.filter((line) => line.label === 'Round trip to the device')).toEqual([{ label: 'Round trip to the device', value: '30 ms', source: 'this computer' }]);
    expect(lines.filter((line) => line.label.includes('hub'))).toEqual([]);
  });

  it('RA-067: the bytes are a decimal rate', () => {
    expect([rateText(900), rateText(1_500), rateText(2_340_000), rateText(undefined)]).toEqual(['900 B/s', '1.5 kB/s', '2.3 MB/s', 'Unknown']);
  });
});
