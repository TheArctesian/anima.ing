export interface ShellFacts {
  readonly origin: string;
  readonly port: number;
  readonly linkKey: string;
  readonly token?: string;
}

/** Runs in the page before the client, so the client shows its Mac application. Its text is sent, so it uses nothing outside itself. */
export function standInShell({ origin, port, linkKey, token }: ShellFacts): void {
  const handlers = new Map<number, (message: unknown) => void>();
  let next = 1;
  let settings: string | null = null;
  const commands: Record<string, (args: Record<string, unknown>) => unknown> = {
    access_token_read: () => token ?? 'design-not-a-secret',
    hub_listener_check: () => 'own',
    link_status: () => ({ joined: true, state: 'up', port, publicKey: linkKey, path: 'direct', latencyMs: 4 }),
    link_ports: () => ({ open: [] }),
    settings_file_read: () => ({ path: '~/.anima/settings.json', text: settings }),
    settings_file_write: (args) => {
      settings = JSON.stringify(args.document);
      return { path: '~/.anima/settings.json', text: settings };
    },
    agent_threads_list: () => [],
    agent_runner_watch: () => null,
    'plugin:event|listen': (args) => args.handler,
    'plugin:event|unlisten': () => null,
    'plugin:updater|check': () => null,
    'plugin:log|log': () => null,
  };
  if (localStorage.getItem('anima.theme') === null) localStorage.setItem('anima.theme', 'light');
  localStorage.setItem('anima.hubAddress', origin);
  localStorage.setItem('anima.hostedHub', origin);
  localStorage.setItem(`anima.vpn.last.${origin}.extension`, 'on');
  Reflect.set(window, 'isTauri', true);
  Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
  Reflect.set(window, '__TAURI_INTERNALS__', {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main', label: 'main' } },
    transformCallback: (handler: (message: unknown) => void) => {
      const id = next++;
      handlers.set(id, handler);
      return id;
    },
    unregisterCallback: (id: number) => handlers.delete(id),
    convertFileSrc: (path: string) => path,
    invoke: (command: string, args: Record<string, unknown> = {}) => {
      const answer = commands[command];
      return answer === undefined ? Promise.reject(Object.assign(new Error(command), { code: 'failed' })) : Promise.resolve(answer(args));
    },
  });
}
