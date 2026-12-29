// Hooks a QualityMeter to one Guacamole tunnel: it hears the hub's messages, Anima's gateway's `lag` and the drawn
// frames, and sends the internal `quality` report once each second (RA-067, K4 Section 4).
import Guacamole from '../vendor/guacamole.js';
import { gatewayLag, pingSentAt, QualityMeter, type QualityNumbers, type SecondReport } from './meter';

export type { QualityNumbers, SecondReport } from './meter';

/** The quality presets of K1, in the lower case of K4 Section 4 (RA-069). */
export type PresetName = 'low' | 'balanced' | 'sharp' | 'lossless';

/** What the view reads of the quality of one open tunnel, and how it changes the preset. */
export interface QualityFeed {
  numbers(): QualityNumbers;
  /** Hears each closed second, with the numbers after it; the function it returns stops the hearing. */
  listen(listener: (numbers: QualityNumbers, second: SecondReport) => void): () => void;
  /** Switches the open session to `preset`; send it only to a hub that gives `Session.quality` (K4 Section 4). */
  preset(preset: PresetName): void;
}

/** The time and the timers of the watch; the browser's by default. */
export interface QualityClock {
  now(): number;
  every(ms: number, run: () => void): () => void;
  /** Runs `run` before each picture that the screen shows; the function it returns stops it. */
  frames(run: () => void): () => void;
}

const REPORT_MS = 1000;

export const BROWSER_CLOCK: QualityClock = {
  // The library stamps each ping with `new Date().getTime()`, so the answer is read on that clock.
  now: () => Date.now(),
  every: (ms, run) => {
    const handle = setInterval(run, ms);
    return () => {
      clearInterval(handle);
    };
  },
  frames: (run) => {
    // A window that paints nothing (a test outside a DOM) shows no picture, so no frame counts as dropped.
    if (typeof requestAnimationFrame !== 'function') return () => undefined;
    let handle = 0;
    const next = () => {
      run();
      handle = requestAnimationFrame(next);
    };
    handle = requestAnimationFrame(next);
    return () => {
      cancelAnimationFrame(handle);
    };
  },
};

export interface QualityWatch {
  readonly feed: QualityFeed;
  /** Give it the text of each message from the hub. */
  heard(message: string): void;
  /** Safe to call more than once. */
  stop(): void;
}

/** The report, with an empty round trip when no ping was answered in the second (K4 Section 4). */
function report(second: SecondReport): string[] {
  const roundTrip = second.hubRoundTripMs === undefined ? '' : String(second.hubRoundTripMs);
  return ['quality', roundTrip, String(second.frames), String(second.dropped), String(second.bytes)];
}

export function watchQuality(tunnel: Guacamole.Tunnel, client: Guacamole.Client, clock: QualityClock = BROWSER_CLOCK): QualityWatch {
  const meter = new QualityMeter();
  const listeners = new Set<(numbers: QualityNumbers, second: SecondReport) => void>();
  const instruction = tunnel.oninstruction;
  // guacamole-common-js ignores `lag`, so it stops here.
  tunnel.oninstruction = (opcode, args) => {
    if (opcode !== 'lag') {
      instruction?.(opcode, args);
      return;
    }
    const lag = gatewayLag(args);
    if (lag !== undefined) meter.lagged(...lag);
  };
  const display = client.getDisplay();
  // `sync` queues its frame before `onsync` runs, so this empty frame completes right after it is drawn.
  client.onsync = () => {
    display.flush(() => {
      meter.drew();
    });
  };
  const stopFrames = clock.frames(() => {
    meter.painted();
  });
  const stopReports = clock.every(REPORT_MS, () => {
    const second = meter.close();
    // The library sends nothing until the tunnel is open; a hub older than R-911 drops the instruction.
    tunnel.sendMessage(Guacamole.Tunnel.INTERNAL_DATA_OPCODE, ...report(second));
    for (const listener of listeners) listener(meter.numbers, second);
  });
  let stopped = false;
  return {
    feed: {
      numbers: () => meter.numbers,
      listen: (listener) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
      preset: (preset) => {
        if (!stopped) tunnel.sendMessage('preset', preset);
      },
    },
    heard: (message) => {
      meter.received(message.length);
      const sentAt = pingSentAt(message);
      if (sentAt !== undefined) meter.answered(sentAt, clock.now());
    },
    stop: () => {
      if (stopped) return;
      stopped = true;
      stopFrames();
      stopReports();
      listeners.clear();
      client.onsync = null;
    },
  };
}
