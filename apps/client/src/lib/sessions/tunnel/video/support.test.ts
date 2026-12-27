import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FAKE_DECODER, FakeChunk, FakeDecoder } from '../fake/decoder.fixture';
import { canShowVideo, CHECK_LIMIT_MS, type ReadPixel } from './support';

/** The rows of the two pictures, one for each kind of colours. */
const HEIGHTS = [192, 640] as const;

/** The four colours of the picture that is named by its height, each part `off` levels beside its value. */
const colours = (off: (height: number) => number): ReadPixel => (picture, x, y) => {
  const height = Number((picture as unknown as { name: string }).name);
  const rows = [
    [[225, 40, 160], [40, 220, 60]],
    [[50, 70, 200], [235, 235, 235]],
  ];
  return rows[y < height / 2 ? 0 : 1]?.[x < 160 ? 0 : 1]?.map((level) => level + off(height));
};
const right = colours(() => 8);

const givePictures = () => HEIGHTS.map((height, at) => FakeDecoder.made[at]?.gives(String(height)));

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
  it('a decoder that gives both pictures in their colours can, and is closed after the check', async () => {
    const answer = canShowVideo(FAKE_DECODER, right);
    const pictures = givePictures();
    expect(await answer).toBe(true);
    expect(pictures.map((picture) => picture?.closed)).toEqual([true, true]);
    expect(FakeDecoder.made.map(({ state }) => state)).toEqual(['closed', 'closed']);
  });

  it('K4 §4: the decoder is told the colours, which follow from the rows of the picture', async () => {
    const answer = canShowVideo(FAKE_DECODER, right);
    expect(FakeDecoder.made.map(({ config }) => [config?.codec, config?.colorSpace?.matrix])).toEqual([
      ['vp8', 'smpte170m'],
      ['vp8', 'bt709'],
    ]);
    givePictures();
    await answer;
  });

  it.each(HEIGHTS)('a decoder that takes the picture of %i rows for the other kind of colours cannot', async (wrong) => {
    const answer = canShowVideo(FAKE_DECODER, colours((height) => (height === wrong ? 27 : 0)));
    givePictures();
    expect(await answer).toBe(false);
  });

  it('a decoder that refuses the format cannot', async () => {
    const answer = canShowVideo(FAKE_DECODER, right);
    for (const decoder of FakeDecoder.made) decoder.fails();
    expect(await answer).toBe(false);
  });

  it('a decoder that keeps a picture back cannot, and the session does not wait for it', async () => {
    const answer = canShowVideo(FAKE_DECODER, right);
    FakeDecoder.made[0]?.gives('192');
    vi.advanceTimersByTime(CHECK_LIMIT_MS);
    expect(await answer).toBe(false);
    expect(FakeDecoder.latest().state).toBe('closed');
  });
});
