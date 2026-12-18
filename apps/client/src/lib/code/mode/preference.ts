const MODE = 'anima.code.mode';

export type CodeMode = 'code' | 'chat';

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
