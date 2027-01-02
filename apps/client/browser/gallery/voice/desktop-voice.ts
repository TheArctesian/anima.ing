import type { BrowserContext, Page } from '@playwright/test';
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
  const orders: string[] = [];
  Reflect.set(window, '__voiceOrders', orders);
  shell.invoke = (command, args) => {
    if (command.startsWith('voice_')) orders.push(command);
    if (command === 'this_machine_read') return Promise.resolve({ name: 'mac-mini', user: 'ann', os: 'MACOS', vpnAddress: address, sshListening: true });
    return command.startsWith('voice_') ? Promise.resolve(status) : others(command, args);
  };
}

/** The commands of voice control that the page gave since it loaded. */
export function voiceOrders(page: Page): Promise<string[]> {
  return page.evaluate(() => Reflect.get(window, '__voiceOrders') as string[]);
}

export async function installVoice(context: BrowserContext, world: VoiceWorld): Promise<void> {
  await context.addInitScript(answerVoice, world);
}
