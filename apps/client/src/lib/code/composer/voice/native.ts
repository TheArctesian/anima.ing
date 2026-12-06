import { invoke, isTauri } from '@tauri-apps/api/core';
import { isMac } from '$lib/platform/mac';
import { isMobile } from '$lib/platform/mobile';
import { CAN, cannot, type Can } from '../draft';

export type VoiceAction = 'probe' | 'start' | 'read' | 'finish' | 'cancel';
export type VoiceStatus =
  | { readonly state: 'unavailable' | 'idle' | 'busy' | 'preparing' | 'transcribing' | 'ready' }
  | { readonly state: 'recording'; readonly level: number }
  | { readonly state: 'failed'; readonly reason: string }
  | { readonly state: 'done'; readonly text: string };

export function hasVoiceShell(): boolean {
  return isTauri() && !isMobile(navigator) && isMac(navigator.userAgent);
}

export function voiceAction(action: VoiceAction, session?: string): Promise<VoiceStatus> {
  return invoke('code_dictation', { action, ...(session === undefined ? {} : { session }) });
}

export function dictationCapability(): Can {
  return hasVoiceShell() ? CAN : cannot('On-device voice input is available in the macOS app.');
}
