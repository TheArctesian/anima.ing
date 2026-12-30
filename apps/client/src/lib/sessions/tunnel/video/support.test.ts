import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FAKE_DECODER, FakeChunk, FakeDecoder } from '../fake/decoder.fixture';
import { canShowVideo, CHECK_LIMIT_MS, type ReadPixel } from './support';

/** The four colours of the picture, each part `off` levels beside its value. */
const colours = (off: number): ReadPixel => (_picture, x, y) => {
  const rows = [
    [[200, 40, 40], [40, 160, 60]],
    [[50, 70, 200], [235, 235, 235]],
  ];
  return rows[y < 96 ? 0 : 1]?.[x < 160 ? 0 : 1]?.map((level) => level + off);
};

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal('EncodedVideoChunk', FakeChunk);
  FakeDecoder.made = [];
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe('whether a window can show the video (DRS-004)', () => {
  it('a decoder that gives the picture in its colours can, and is closed after the check', async () => {
    const answer = canShowVideo(FAKE_DECODER, colours(5));
    const picture = FakeDecoder.latest().gives('check');
    expect(await answer).toBe(true);
    expect(picture.closed).toBe(true);
    expect(FakeDecoder.latest().state).toBe('closed');
  });

  it('a decoder with wrong colours cannot', async () => {
    const answer = canShowVideo(FAKE_DECODER, colours(40));
    FakeDecoder.latest().gives('check');
    expect(await answer).toBe(false);
  });

  it('a decoder that refuses the format cannot', async () => {
    const answer = canShowVideo(FAKE_DECODER, colours(0));
    FakeDecoder.latest().fails();
    expect(await answer).toBe(false);
  });

  it('a decoder that keeps the picture back cannot, and the session does not wait for it', async () => {
    const answer = canShowVideo(FAKE_DECODER, colours(0));
    vi.advanceTimersByTime(CHECK_LIMIT_MS);
    expect(await answer).toBe(false);
    expect(FakeDecoder.latest().state).toBe('closed');
  });
});
