import type { PreviewCapture, SendPreview } from '../../../composer/context/preview-evidence';
import type { Server } from '../../../details/model';
import type { LocalPreviewOwner } from '../../../panel/browser/embedded/memory';
import { LocalPreviewEndpoints, type LocalPreviewOpening } from '../preview-endpoints';

type Receive = (thread: string, capture: PreviewCapture, note: string) => boolean;

export function bindLocalPreview(
  ownerOf: () => LocalPreviewOwner | undefined,
  prepareDock: () => void,
  receiveMain: Receive,
  receiveSide: Receive,
) {
  let opening = $state<LocalPreviewOpening | null>(null);
  const endpoints = LocalPreviewEndpoints.forWorkspace(ownerOf);
  const state = $derived(endpoints.workspace(opening, ownerOf()));

  function toggle(thread: string, port?: string, openPort?: number): void {
    const owner = ownerOf();
    if (thread !== owner?.thread) return;
    const next = state.open && port === undefined && openPort === undefined ? null : { ...owner, port, openPort };
    prepareDock();
    opening = next;
  }

  function openServer(server: Server): void {
    const owner = ownerOf();
    if (owner !== undefined && state.servers.includes(server)) toggle(owner.thread, undefined, server.port);
  }

  const capture: SendPreview = (image, note, recipient) => {
    if (opening === null || !state.open) return false;
    return recipient.kind === 'side'
      ? receiveSide(recipient.thread, image, note)
      : opening.thread === recipient.thread && receiveMain(recipient.thread, image, note);
  };

  return {
    endpoints,
    get opening() { return opening; },
    get visible() { return state.open; },
    get servers() { return state.servers; },
    current: (selected: LocalPreviewOpening) => opening === selected && state.open,
    close: () => { opening = null; },
    toggle,
    openServer,
    capture,
  };
}
