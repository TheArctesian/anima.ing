import { describe, expect, it } from 'vitest';
import { gatewayLag, pingSentAt, QualityMeter, UNKNOWN_QUALITY } from './meter';

describe('the numbers of one second (RA-067)', () => {
  it('RA-067: before the first second each number is unknown', () => {
    expect(new QualityMeter().numbers).toEqual(UNKNOWN_QUALITY);
  });

  it('RA-067: a second gives the mean round trip of its ping answers, its frames and its bytes', () => {
    const meter = new QualityMeter();
    meter.answered(1000, 1040);
    meter.answered(1500, 1561);
    meter.received(1200);
    meter.received(300);
    meter.drew();
    meter.painted();
    expect(meter.close()).toEqual({ hubRoundTripMs: 51, frames: 1, dropped: 0, bytes: 1500 });
    expect(meter.numbers).toMatchObject({ hubRoundTripMs: 51, framesPerSecond: 1, droppedFramesPerSecond: 0, bytesPerSecond: 1500 });
  });

  it('RA-067: frames drawn between two pictures on screen count all but the newest as dropped', () => {
    const meter = new QualityMeter();
    meter.drew();
    meter.drew();
    meter.drew();
    meter.painted();
    meter.drew();
    meter.painted();
    expect(meter.close()).toMatchObject({ frames: 4, dropped: 2 });
  });

  it('RA-067: a second with no picture on screen (a hidden tab) drops no frame', () => {
    const meter = new QualityMeter();
    meter.drew();
    meter.drew();
    meter.drew();
    expect(meter.close()).toMatchObject({ frames: 3, dropped: 0 });
    meter.drew();
    meter.painted();
    expect(meter.close()).toMatchObject({ frames: 1, dropped: 0 });
  });

  it('RA-067: a second with no ping answer reports no round trip and keeps the last one shown', () => {
    const meter = new QualityMeter();
    meter.answered(0, 30);
    meter.close();
    expect(meter.close().hubRoundTripMs).toBeUndefined();
    expect(meter.numbers.hubRoundTripMs).toBe(30);
  });

  it('RA-067: an answer from the future or from long ago is not a round trip', () => {
    const meter = new QualityMeter();
    meter.answered(2000, 1000);
    meter.answered(0, 600_001);
    expect(meter.close().hubRoundTripMs).toBeUndefined();
  });

  it("RA-067: the gateway's lag shows at once and stays through the seconds", () => {
    const meter = new QualityMeter();
    meter.lagged(40, 5);
    expect(meter.numbers).toMatchObject({ gatewayRoundTripMs: 40, processingLagMs: 5 });
    meter.close();
    expect(meter.numbers).toMatchObject({ gatewayRoundTripMs: 40, processingLagMs: 5 });
  });
});

describe('what the hub and the gateway send (K4 Section 4)', () => {
  it("K4 §4: the hub's answer to a ping gives the time it was sent", () => {
    expect(pingSentAt('0.,4.ping,13.1730700000000;')).toBe(1_730_700_000_000);
  });

  it('K4 §4: any other message, or a ping whose length is wrong, gives no time', () => {
    for (const message of ['4.sync,13.1730700000000;', '0.,4.ping,12.1730700000000;', '0.,4.ping,2.12;3.nop;', '0.,36.00000000-0000-4000-8000-000000000000;']) {
      expect(pingSentAt(message), message).toBeUndefined();
    }
  });

  it('K4 §4: a lag of two plain numbers is read, and any other form is not', () => {
    expect(gatewayLag(['40', '5'])).toEqual([40, 5]);
    for (const args of [['40'], ['40', '5', '1'], ['-1', '5'], ['4.0', '5'], ['', '5'], ['1234567890', '5']]) {
      expect(gatewayLag(args), args.join(',')).toBeUndefined();
    }
  });
});
