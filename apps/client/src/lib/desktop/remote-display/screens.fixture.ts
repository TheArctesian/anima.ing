import type { Area, ScreenEvent, ScreenMessage, ScreenShell } from './remote-display';

interface Opened {
  readonly id: number;
  readonly url: string;
  readonly hear: (event: ScreenEvent) => void;
}

/** The native side of the screens, driven by hand. */
export function fakeScreens() {
  const opened: Opened[] = [];
  const sent: ScreenMessage[] = [];
  const placed: { readonly frame: Area | undefined; readonly holes: readonly Area[] }[] = [];
  const closed: number[] = [];
  const shell: ScreenShell = {
    open: (id, url, hear) => {
      opened.push({ id, url, hear });
      return Promise.resolve();
    },
    send: (_, messages) => {
      sent.push(...messages);
      return Promise.resolve();
    },
    place: (_, frame, holes) => {
      placed.push({ frame, holes });
      return Promise.resolve();
    },
    close: (id) => {
      closed.push(id);
      return Promise.resolve();
    },
  };
  const tell = (event: ScreenEvent) => {
    opened.at(-1)?.hear(event);
  };
  return { shell, opened, sent, placed, closed, tell };
}
