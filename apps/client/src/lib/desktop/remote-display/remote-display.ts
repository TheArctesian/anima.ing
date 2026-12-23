import { Channel, invoke } from '@tauri-apps/api/core';

/** What the native screen of a Mac tells the page (RA-084). */
export type ScreenEvent =
  | { readonly kind: 'opened' }
  | { readonly kind: 'text'; readonly text: string }
  /** The gateway signed in and passes the device's own bytes, which stay on the native side. */
  | { readonly kind: 'passed' }
  | { readonly kind: 'size'; readonly width: number; readonly height: number }
  | { readonly kind: 'copied'; readonly text: string }
  | { readonly kind: 'closed'; readonly code: number };

export type ScreenMessage =
  | { readonly kind: 'text'; readonly text: string }
  | { readonly kind: 'key'; readonly keysym: number; readonly pressed: boolean }
  | { readonly kind: 'paste'; readonly text: string };

/** A rectangle of the page, in CSS pixels. */
export interface Area {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/** The native screens of the iPhone app. A rejection never holds the URL, whose query is the ticket token (LOG-007). */
export interface ScreenShell {
  open(id: number, url: string, hear: (event: ScreenEvent) => void): Promise<void>;
  send(id: number, messages: readonly ScreenMessage[]): Promise<void>;
  /** Shows the screen at `frame` except in `holes`; no frame hides it. */
  place(id: number, frame: Area | undefined, holes: readonly Area[]): Promise<void>;
  close(id: number): Promise<void>;
}

export const nativeScreens: ScreenShell = {
  open: (id, url, hear) => {
    const onEvent = new Channel<ScreenEvent>();
    onEvent.onmessage = hear;
    return invoke('remote_display_open', { id, url, onEvent });
  },
  send: (id, messages) => invoke('remote_display_send', { id, messages }),
  place: (id, frame, holes) => invoke('remote_display_place', { id, frame: frame ?? null, holes }),
  close: (id) => invoke('remote_display_close', { id }),
};
