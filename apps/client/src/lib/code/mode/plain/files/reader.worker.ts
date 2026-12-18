import { read, type ReadResult } from './read';

// This worker accepts only local File bytes. Disable network APIs before reading any input.
for (const name of ['fetch', 'XMLHttpRequest', 'WebSocket', 'EventSource', 'WebTransport', 'importScripts', 'Worker']) {
  Object.defineProperty(globalThis, name, { value: undefined });
}
function finish(result: ReadResult): void {
  self.postMessage({ attachment: result });
}

self.onmessage = (event: MessageEvent<File>) => {
  void read(event.data).then(finish, () => finish({ problem: 'The file could not be read.' }));
};
