// A remote desktop at the far end of the Guacamole tunnel, inside the page: it draws a first picture, plays a video and hears the pointer.
import type { Page } from "../../engine.ts";
import { encoded } from "../../../gateway/guacamole.ts";
import { serveInPage } from "../tunnel.ts";

export const SCREEN = { width: 1920, height: 1080 };
export const WHOLE = { x: 0, y: 0, ...SCREEN };
/** Where the video plays, as in the video of the gateway bench. */
export const WINDOW = { x: 320, y: 180, width: 1280, height: 720 };
/** The frames of the video that repeat. */
const PICTURES = 8;
/** The characters of the image bytes in one `blob` (`BLOB_BYTES` in `crates/anima-gateway/src/frames.rs`, as base64). */
const BLOB_CHARACTERS = 8064;

/** Runs in the page before a session: photograph-like pictures as JPEG, cut in the instructions of the gateway, each a message as the hub passes them. */
const PICTURE_MAKER = `(() => {
  const written = (...elements) => elements.map((one) => String(one).length + '.' + one).join(',') + ';';
  const pictureOf = (area, turn) => {
    const canvas = Object.assign(document.createElement('canvas'), { width: area.width, height: area.height });
    const draw = canvas.getContext('2d');
    const sky = draw.createLinearGradient(0, 0, area.width, area.height);
    sky.addColorStop(0, 'hsl(' + turn * 9 + ' 60% 40%)');
    sky.addColorStop(1, 'hsl(' + (turn * 9 + 120) + ' 50% 60%)');
    draw.fillStyle = sky;
    draw.fillRect(0, 0, area.width, area.height);
    let seed = 7;
    const next = (most) => (seed = (seed * 48271) % 2147483647) % most;
    for (let at = 0; at < 3000; at++) {
      draw.fillStyle = 'hsl(' + next(360) + ' ' + (20 + next(60)) + '% ' + (20 + next(60)) + '% / 0.5)';
      draw.beginPath();
      draw.arc((next(area.width) + turn * 12) % area.width, next(area.height), 2 + next(24), 0, 7);
      draw.fill();
    }
    const text = canvas.toDataURL('image/jpeg', 0.8).split(',')[1];
    const blobs = [];
    for (let at = 0; at < text.length; at += ${BLOB_CHARACTERS}) blobs.push(written('blob', 0, text.slice(at, at + ${BLOB_CHARACTERS})));
    return [written('img', 0, 14, 0, 'image/jpeg', area.x, area.y), ...blobs, written('end', 0)];
  };
  const videoOf = (area) => Array.from({ length: ${PICTURES} }, (_, turn) => pictureOf(area, turn));
  window.__desktop = { written, first: pictureOf(${JSON.stringify(WHOLE)}, 0), videoOf, drawn: [], moves: [], movedAt: null, show: null, onDrawn: null };
  document.addEventListener('mousemove', (event) => { window.__desktop.movedAt = event.timeStamp; }, true);
})()`;

/** Runs in the page once the tunnel is open. */
const DESKTOP = `(peer) => {
  const desktop = window.__desktop;
  const sent = new Map();
  let stamp = 0;
  desktop.show = (picture) => {
    sent.set(String(++stamp), performance.now());
    for (const message of picture) peer.say(message);
    peer.say(desktop.written('sync', stamp));
  };
  peer.heard = (message) => {
    const now = performance.now();
    if (message.startsWith('0.,4.ping')) return void peer.say(message);
    if (message.startsWith('5.mouse')) return void desktop.moves.push(now - desktop.movedAt);
    if (!message.startsWith('4.sync')) return;
    const answered = message.split(',')[1].split('.')[1].replace(';', '');
    const start = sent.get(answered);
    if (start === undefined) return;
    sent.delete(answered);
    desktop.onDrawn?.();
    // The client drew the frame in its canvas: the next frame of the page shows it.
    requestAnimationFrame(() => {
      const after = new MessageChannel();
      after.port1.onmessage = () => { desktop.drawn.push({ canvas: now - start, shown: performance.now() - start }); after.port1.close(); };
      after.port2.postMessage(null);
    });
  };
  peer.say(${JSON.stringify(encoded("", "0190e000-0000-7000-8000-000000000001"))});
  peer.say(desktop.written('size', 0, ${SCREEN.width}, ${SCREEN.height}));
  desktop.show(desktop.first);
}`;

export async function serveDesktop(page: Page): Promise<void> {
  await page.evaluate(PICTURE_MAKER);
  await serveInPage(page, "/tunnel", DESKTOP);
}
