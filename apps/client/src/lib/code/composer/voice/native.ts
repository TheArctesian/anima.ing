import { hasVoiceShell } from '$lib/desktop/dictation';
import { CAN, cannot, type Can } from '../draft';

export { hasVoiceShell, voiceAction, type VoiceStatus } from '$lib/desktop/dictation';

export function dictationCapability(): Can {
  return hasVoiceShell() ? CAN : cannot('On-device voice input is available in the macOS app.');
}
