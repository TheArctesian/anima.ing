const ENABLED = 'anima.code.chat-mode.enabled';
const MODE = 'anima.code.mode';

export type CodeMode = 'code' | 'chat';

export function chatModeEnabled(): boolean {
  try {
    return localStorage.getItem(ENABLED) === 'true';
  } catch {
    return false;
  }
}

export function setChatModeEnabled(enabled: boolean): void {
  if (enabled) localStorage.setItem(ENABLED, 'true');
  else {
    localStorage.removeItem(ENABLED);
    sessionStorage.removeItem(MODE);
  }
}

export function windowMode(): CodeMode {
  try {
    return sessionStorage.getItem(MODE) === 'chat' ? 'chat' : 'code';
  } catch {
    return 'code';
  }
}

export function saveWindowMode(mode: CodeMode): void {
  try {
    sessionStorage.setItem(MODE, mode);
  } catch {
    // Switching is still usable for the current visit.
  }
}
