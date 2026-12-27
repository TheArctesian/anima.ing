import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { instruction } from '../../synthetic/tunnels';

test.use({ signedIn: true, reducedMotion: 'reduce' });

// Take the protocol independently from the hub. The client must negotiate the same codec.
const route = new URL('../../../../../crates/hub/src/fleet/sessions/tunnel/route.rs', import.meta.url);
const codec = /const VIDEO: &str = "video=(h264|vp8)";/.exec(readFileSync(route, 'utf8'))?.[1];
if (!codec) throw new Error('Unknown hub video protocol');

// Control decoder output while retaining the browser's real VideoFrame and canvas clipping.
async function decoder(page: Page, colourMatch: boolean, rejectTall = false) {
  await page.addInitScript(({ match, codec, rejectTall }) => {
    class FixtureDecoder {
      readonly output: VideoFrameOutputCallback;

      constructor(init: VideoDecoderInit) { this.output = init.output; }
      configure(config: VideoDecoderConfig) {
        if (config.codec !== (codec === 'vp8' ? 'vp8' : 'avc1.42E033')) throw new Error('Unexpected decoder codec');
      }
      close() { /* The output frame belongs to the client. */ }
      decode(chunk: EncodedVideoChunk) {
        // The synthetic stream sends one marker byte. All other chunks are the real colour probes.
        const probe = chunk.byteLength > 1 && codec === 'vp8';
        const bytes = new Uint8Array(chunk.byteLength);
        chunk.copyTo(bytes);
        const height = probe ? new DataView(bytes.buffer).getUint16(8, true) & 0x3fff : 192;
        if (height !== 192 && height !== 640) throw new Error('Unexpected video height');
        const canvas = document.createElement('canvas');
        canvas.width = 320;
        canvas.height = height;
        const context = canvas.getContext('2d');
        if (!context) throw new Error('Missing video fixture canvas');
        const quadrants = probe
          ? [[225, 40, 160], [40, 220, 60], [50, 70, 200], [235, 235, 235]]
          : [[200, 40, 40], [40, 160, 60], [50, 70, 200], [235, 235, 235]];
        const tile = context.createImageData(160, height / 2);
        quadrants.forEach((colour, index) => {
          const rgba = [...(match && !(rejectTall && height === 640) ? colour : [0, 0, 0]), 255];
          for (let i = 0; i < tile.data.length; i += 4) tile.data.set(rgba, i);
          context.putImageData(tile, (index % 2) * 160, Math.floor(index / 2) * height / 2);
        });
        const frame = new VideoFrame(canvas, { timestamp: 0 });
        queueMicrotask(() => this.output(frame));
      }
    }
    Object.defineProperty(window, 'VideoDecoder', { value: FixtureDecoder });
  }, { match: colourMatch, codec, rejectTall });
}

async function open(page: Page, match: boolean, rejectTall = false) {
  await decoder(page, match, rejectTall);
  const useVideo = match && !rejectTall;
  const requests: (string | null)[] = [];
  await page.routeWebSocket(url => url.pathname === '/tunnel', socket => {
    requests.push(new URL(socket.url()).searchParams.get('video'));
    const send = (op: string, ...args: (number | string)[]) => socket.send(instruction(op, ...args));
    send('', '00000000-0000-4000-8000-000000000001');
    send('size', 0, 320, 192);
    send('rect', 0, 0, 0, 320, 192);
    send('cfill', 12, 0, 32, 64, 96, 255);
    send('sync', 1);
    if (useVideo) {
      send('video', 1, 0, 'video/' + codec);
      send('blob', 1, 'AQ==');
      send('areas', 1, 0, 0, 160, 96, 160, 96, 160, 96);
      send('rect', 0, 236, 44, 8, 8);
      // OVER draws the marker without clearing pixels outside it.
      send('cfill', 14, 0, 240, 180, 20, 255);
      send('sync', 2);
    }
  });
  await page.goto('/devices');
  await page.getByRole('button', { name: 'VNC to mac-mini' }).click();
  const display = page.locator('[data-display]');
  await expect(display.locator(':scope > div')).toBeVisible();
  expect(requests).toEqual([useVideo ? codec : null]);
  return display;
}

for (const match of [true, false]) {
  test('DRS-004: ' + (match ? 'clip VNC video to two changed regions and restore drawing' : 'keep VNC pictures when the colour probe fails'), async ({ page, watch }, info) => {
    const display = await open(page, match);
    const base = [32, 64, 96];
    const expected = match ? [[200, 40, 40], [240, 180, 20], base, [235, 235, 235]] : [base, base, base, base];
    await expect.poll(() => display.locator('canvas:visible').evaluateAll((canvases, { colours, baseColour }) =>
      canvases.some(canvas => {
        if (!(canvas instanceof HTMLCanvasElement)) return false;
        const context = canvas.getContext('2d');
        if (!context) return false;
        const untouched = context.getImageData(200, 48, 1, 1).data;
        if (!baseColour.every((value, index) => Math.abs((untouched[index] ?? 0) - value) < 5)) return false;
        return colours.every((colour, index) => {
          const pixel = context.getImageData(80 + (index % 2) * 160, 48 + Math.floor(index / 2) * 96, 1, 1).data;
          return colour.every((channel, part) => Math.abs((pixel[part] ?? 0) - channel) < 5);
        });
      }), { colours: expected, baseColour: base })).toBe(true);
    await display.screenshot({ path: info.outputPath('display.png') });
    expect(watch.pageErrors).toEqual([]);
  });
}

if (codec === 'vp8') {
  test('DRS-004: reject VP8 when only the tall picture has incorrect colours', async ({ page, watch }) => {
    await open(page, true, true);
    expect(watch.pageErrors).toEqual([]);
  });
}
