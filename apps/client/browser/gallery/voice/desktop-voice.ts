import type { BrowserContext } from '@playwright/test';
import type { VoiceStatus } from '../../../src/lib/desktop/voice/shell';

export interface VoiceWorld {
  readonly status: VoiceStatus;
  /** The VPN address of the Mac that shows the page. */
  readonly address: string;
}

/** Runs in the page, after the stand-in shell: it answers only the commands of voice control and the read of this Mac. */
function answerVoice({ status, address }: VoiceWorld): void {
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown> };
  const others = shell.invoke;
  shell.invoke = (command, args) => {
    if (command === 'this_machine_read') return Promise.resolve({ name: 'mac-mini', user: 'ann', os: 'MACOS', vpnAddress: address, sshListening: true });
    return command.startsWith('voice_') ? Promise.resolve(status) : others(command, args);
  };
}

export async function installVoice(context: BrowserContext, world: VoiceWorld): Promise<void> {
  await context.addInitScript(answerVoice, world);
}
