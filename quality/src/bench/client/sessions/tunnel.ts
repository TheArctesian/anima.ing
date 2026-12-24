// A tunnel whose far end is in the page: a routed socket of Playwright passes each message through the harness, which costs more than the page does with it.
import type { Page } from "../engine.ts";

/**
 * In place of the socket to `path`: `serve(peer)` runs once it is open. `peer.say` gives the page one message in a task of its own, as a socket does, and
 * `peer.heard` gets each message of the page. With a `rate`, in bytes each ms, the socket holds what the link did not take yet; `peer.taken()` is when it will be empty.
 */
const FAR_END = `((path, serve, rate) => {
  const Before = window.WebSocket;
  const sizeOf = (data) => typeof data === 'string' ? data.length : data.byteLength;
  class Tunnel extends EventTarget {
    constructor(url, protocol) {
      if (new URL(url).pathname !== path) return new Before(url, protocol);
      super();
      this.readyState = 0;
      this.binaryType = 'blob';
      this.free = 0;
      const messages = this.messages = new MessageChannel();
      messages.port1.onmessage = ({ data }) => { if (this.readyState === 1) this.tell(new MessageEvent('message', { data })); };
      this.peer = { say: (data) => messages.port2.postMessage(data), heard: () => undefined, taken: () => this.free };
      setTimeout(() => {
        this.readyState = 1;
        // The page may send in its open event.
        serve(this.peer);
        this.tell(new Event('open'));
      });
    }
    get bufferedAmount() { return rate === null ? 0 : Math.max(0, Math.round((this.free - performance.now()) * rate)); }
    tell(event) {
      this['on' + event.type]?.(event);
      this.dispatchEvent(event);
    }
    send(data) {
      if (rate !== null) this.free = Math.max(this.free, performance.now()) + sizeOf(data) / rate;
      this.peer.heard(data);
    }
    close(code = 1000) {
      if (this.readyState === 3) return;
      this.readyState = 3;
      // An open port would keep this socket, and what the page listens with, in the memory of the page.
      this.messages.port1.close();
      setTimeout(() => this.tell(new CloseEvent('close', { code })));
    }
  }
  for (const [at, name] of ['CONNECTING', 'OPEN', 'CLOSING', 'CLOSED'].entries()) Tunnel[name] = at;
  window.WebSocket = Tunnel;
})`;

/** `serve` is the source of a function of the page. */
export async function serveInPage(page: Page, path: string, serve: string, rate: number | null = null): Promise<void> {
  await page.evaluate(`${FAR_END}(${JSON.stringify(path)}, ${serve}, ${rate})`);
}
