// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FAKE_DECODER, FakeChunk, FakeDecoder } from '../fake/decoder.fixture';
import { encodeInstruction, FAKE_TUNNEL_SOCKET, FakeTunnelSocket } from '../fake/socket.fixture';
import { openTunnel, type GuacamoleState, type SessionTunnel } from '../guacamole/tunnel';
import type { DecoderConstructor } from './decoding';
import { PICTURE_LIMIT_MS } from './order';

/** What the canvases of the display drew, in order: a picture of video by its name with its areas, else `copy`. */
let drawn: string[] = [];
const getContext = Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, 'getContext');

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal('EncodedVideoChunk', FakeChunk);
  FakeTunnelSocket.reset();
  FakeDecoder.made = [];
  drawn = [];
  let clip: string[] = [];
  const context = {
    save: () => undefined,
    restore: () => undefined,
    clearRect: () => undefined,
    fillRect: () => undefined,
    beginPath: () => (clip = []),
    rect: (...area: number[]) => clip.push(area.join(',')),
    clip: () => undefined,
    drawImage: (image: { name?: string }) => {
      drawn.push(image.name === undefined ? 'copy' : `${image.name} ${clip.join(' ')}`);
    },
  };
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', { configurable: true, value: () => context });
});

const tunnels: SessionTunnel[] = [];

afterEach(() => {
  for (const tunnel of tunnels.splice(0)) tunnel.close();
  if (getContext !== undefined) Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', getContext);
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

function open(videoDecoder: DecoderConstructor | undefined = FAKE_DECODER) {
  const ends: GuacamoleState[] = [];
  const opening = openTunnel({
    waking: false,
    origin: 'https://hub.anima.ing',
    ticket: { tunnelPath: '/tunnel', token: 'token' },
    WebSocket: FAKE_TUNNEL_SOCKET,
    onend: (state) => ends.push(state),
    videoDecoder,
  });
  if (!opening.ok) throw new Error(opening.error.message);
  tunnels.push(opening.value);
  const socket = FakeTunnelSocket.latest();
  socket.open();
  return { tunnel: opening.value, socket, ends };
}

function startVideo(socket: FakeTunnelSocket): void {
  socket.instruction('size', 0, 640, 480);
  socket.instruction('video', 2, 0, 'video/h264');
}

/** One frame as the gateway sends it: the access unit in blobs, what is new of it, and the `sync`. */
function frame(socket: FakeTunnelSocket, timestamp: number, key: 0 | 1, ...area: number[]): void {
  socket.receive(
    encodeInstruction('blob', 2, btoa('ab')) +
      encodeInstruction('blob', 2, btoa('c')) +
      encodeInstruction('areas', key, ...area) +
      encodeInstruction('sync', timestamp),
  );
}

const answers = (socket: FakeTunnelSocket) => socket.sentInstructions().filter(([opcode]) => opcode === 'sync' || opcode === 'video');

describe('the video of a remote display (DRS-004, K4 Section 4)', () => {
  it('K4 §2: the client asks for video only when its window decodes it', () => {
    expect(open().socket.url).toBe('wss://hub.anima.ing/tunnel?token=token&video=h264');
    const opening = openTunnel({ waking: false, origin: 'https://hub.anima.ing', ticket: { tunnelPath: '/tunnel', token: 'token' }, WebSocket: FAKE_TUNNEL_SOCKET });
    if (opening.ok) tunnels.push(opening.value);
    expect(FakeTunnelSocket.latest().url).toBe('wss://hub.anima.ing/tunnel?token=token');
  });

  it('DRS-004: decodes each access unit and draws only the areas that are new', () => {
    const { socket } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    frame(socket, 2, 0, 16, 32, 48, 64, 100, 0, 8, 8);
    const decoder = FakeDecoder.latest();
    expect(decoder.units).toEqual([
      ['key', [97, 98, 99]],
      ['delta', [97, 98, 99]],
    ]);
    const first = decoder.gives('first');
    const second = decoder.gives('second');
    expect(drawn).toEqual(['first 0,0,640,480', 'second 16,32,48,64 100,0,8,8']);
    expect([first.closed, second.closed]).toEqual([true, true]);
  });

  it('DRS-005: a sync is answered only when the picture before it is drawn', () => {
    const { socket } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    expect(answers(socket)).toEqual([]);
    FakeDecoder.latest().gives('first');
    expect(answers(socket)).toEqual([['sync', '1']]);
  });

  it('DRS-004: a copy after a frame that still decodes waits for its picture', () => {
    const { socket } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    socket.instruction('copy', 0, 0, 0, 64, 64, 14, 0, 128, 128);
    socket.sync(2);
    expect(drawn).toEqual([]);
    FakeDecoder.latest().gives('first');
    expect(drawn).toEqual(['first 0,0,640,480', 'copy']);
  });

  it('DRS-004: a new stream gets a new decoder, and the pictures of the one before still come', () => {
    const { socket } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    const before = FakeDecoder.latest();
    startVideo(socket);
    frame(socket, 2, 1, 0, 0, 320, 240);
    const after = FakeDecoder.latest();
    expect(after).not.toBe(before);
    before.gives('old');
    after.gives('new');
    expect(drawn).toEqual(['old 0,0,640,480', 'new 0,0,320,240']);
  });
});

describe('the end of the video (DRS-004, K4 Section 4)', () => {
  it.each([
    ['a decoder that fails', () => {
      FakeDecoder.latest().fails();
    }],
    ['a decoder that gives no picture', () => {
      vi.advanceTimersByTime(PICTURE_LIMIT_MS);
    }],
  ])('DRS-004: %s ends the video, and the session goes on with pictures', async (_name, breakIt) => {
    const { socket } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    breakIt();
    await Promise.resolve();
    expect(answers(socket)).toEqual([
      ['video', 'off'],
      ['sync', '1'],
    ]);
    // What the gateway sent before it heard that.
    frame(socket, 2, 0, 0, 0, 640, 480);
    expect(answers(socket)).toHaveLength(3);
    expect(FakeDecoder.made).toHaveLength(1);
    expect(drawn).toEqual([]);
  });

  it('K4 §4: a stream of a kind that the client did not ask for ends the video', () => {
    const { socket } = open();
    socket.instruction('video', 2, 0, 'video/vp9');
    expect(answers(socket)).toEqual([['video', 'off']]);
    expect(FakeDecoder.made).toEqual([]);
  });

  it('K4 §5: an error of the gateway does not wait for a picture, and the decoder ends with the session', async () => {
    const { socket, ends } = open();
    startVideo(socket);
    frame(socket, 1, 1, 0, 0, 640, 480);
    socket.gatewayError(0x0203);
    socket.closeWith(1011);
    await vi.advanceTimersByTimeAsync(0);
    expect(ends[0]?.gatewayError).toBe(0x0203);
    expect(FakeDecoder.latest().state).toBe('closed');
    expect(FakeDecoder.latest().gives('late').closed).toBe(true);
    expect(drawn).toEqual([]);
  });
});
