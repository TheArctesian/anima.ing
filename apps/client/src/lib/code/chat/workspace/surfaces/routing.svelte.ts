import type { RunRow } from '$lib/agent-threads/live/run';
import type { PreviewCapture } from '../../../composer/context/preview-evidence';
import type { ThreadSearch } from '../../find/shown.svelte';
import { DeviceDockState } from '../device-dock.svelte';
import { localPreviewOwner } from '../preview-endpoints';
import { bindLocalPreview } from '../preview/routing.svelte';

interface WorkspaceRouting {
  current: () => { readonly thread: string | null; readonly row: RunRow | undefined };
  dock: { changes: boolean; files: boolean };
  find: ThreadSearch;
  closeSide: () => void;
  receiveMain: (thread: string, capture: PreviewCapture, note: string) => boolean;
  receiveSide: (thread: string, capture: PreviewCapture, note: string) => boolean;
}

/** The conversation can keep Side Chat open beside either scoped evidence surface. */
export function workspaceSurfaces({ current, dock, find, closeSide, receiveMain, receiveSide }: WorkspaceRouting) {
  let reviewingTurn = $state<{ thread: string; completion: number }>();

  function clearPanels(): void {
    reviewingTurn = undefined;
    Object.assign(dock, { changes: false, files: false });
  }

  const preview = bindLocalPreview(
    () => { const { thread, row } = current(); return localPreviewOwner(thread, row); },
    () => { devices.close(); clearPanels(); },
    receiveMain,
    receiveSide,
  );
  const devices = new DeviceDockState(() => current().thread, () => { preview.close(); clearPanels(); });

  function close(): void {
    reviewingTurn = undefined;
    closeSide();
    preview.close();
    devices.close();
  }

  function review(thread: string, completion: number): void {
    if (current().thread !== thread) return;
    if (find.shown(thread)) find.close(false);
    close();
    reviewingTurn = { thread, completion };
    dock.files = false;
    dock.changes = true;
  }

  return { preview, devices, get reviewingTurn() { return reviewingTurn; }, clearPanels, close, review };
}
