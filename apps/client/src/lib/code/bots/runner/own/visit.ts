import { linkOpening, type LinkOpening } from '$lib/sources/connect/browser';
import type { AgentThreadLaunchProgram } from '../../api';
import type { Challenge } from './sign-in.svelte';
import { VENDORS } from './vendors';

/** What the one click did when the hub gave the page: false leaves that step to a button. */
export interface Arrival {
  readonly copied: boolean;
  readonly opened: boolean;
}

/** The way from one click to the page of the vendor, which the hub names only later. */
export interface Visit {
  /** The page takes minutes to come: an empty tab must not wait for it. */
  wait(): void;
  arrive(challenge: Challenge): Promise<Arrival>;
  leave(): void;
}

interface LaterCopy {
  give(text: string): Promise<boolean>;
  drop(): void;
}

/** Safari takes a copy only when it starts inside the click, so the write starts now and gets its text later. */
function laterCopy(): LaterCopy {
  if (typeof ClipboardItem === 'undefined' || typeof navigator.clipboard?.write !== 'function') {
    return { give: writeNow, drop: () => undefined };
  }
  let give!: (text: Blob) => void;
  let drop!: (reason: Error) => void;
  const text = new Promise<Blob>((resolve, reject) => {
    give = resolve;
    drop = reject;
  });
  text.catch(() => undefined);
  let written: Promise<boolean>;
  try {
    written = navigator.clipboard.write([new ClipboardItem({ 'text/plain': text })]).then(() => true, () => false);
  } catch {
    written = Promise.resolve(false);
  }
  return {
    give: async (value) => {
      give(new Blob([value], { type: 'text/plain' }));
      return (await written) || writeNow(value);
    },
    drop: () => { drop(new Error('No code came.')); },
  };
}

export async function writeNow(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/**
 * Call it inside the click. A program whose code Anima shows opens its page only after the copy: a browser refuses a copy
 * from a page that lost the focus to a new tab, and the person would stand at the vendor with no code.
 */
export function beginVisit(program: AgentThreadLaunchProgram, opener: () => LinkOpening = linkOpening): Visit {
  return visitWith(VENDORS[program].givesCode, opener);
}

/** The same visit for a sign-in that is not one of the hub: `givesCode` when Anima shows a code for the page. */
export function visitWith(givesCode: boolean, opener: () => LinkOpening = linkOpening): Visit {
  const copy = givesCode ? laterCopy() : null;
  const early = copy === null ? opener() : null;
  return {
    wait: () => early?.close(),
    arrive: async ({ url, code }) => {
      const copied = code !== null && copy !== null && (await copy.give(code));
      if (code !== null && !copied) return { copied, opened: false };
      return { copied, opened: await (early ?? opener()).open(url) };
    },
    leave: () => {
      copy?.drop();
      early?.close();
    },
  };
}
