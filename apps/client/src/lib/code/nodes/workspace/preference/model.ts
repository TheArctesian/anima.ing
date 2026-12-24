import type { RecoveryScope } from '../../../mobile/remote/recovery';
import type { Destination } from '../phone';

// Same alphabet and byte limit as drive::Model. The provider still checks availability.
export function validModel(value: string): boolean {
  if (value.startsWith('@')) return value.length <= 255 && /^@(ollama|lmstudio)\/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$/.test(value);
  return value === '' || /^(?!-)[a-zA-Z0-9._[\]-]{1,64}$/.test(value);
}

// Shared computers can opt into extra loopback runtimes. Managed workspaces cannot.
export function validRemoteModel(value: string): boolean {
  if (!value.startsWith('@local/')) return value.startsWith('@') && validModel(value);
  const match = /^@local\/([1-9][0-9]{3,4})\/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$/.exec(value);
  const port = Number(match?.[1]);
  return value.length <= 255 && !value.includes('://') && port >= 1024 && port <= 65535 && port !== 1234 && port !== 11434;
}

function key(scope: RecoveryScope, target: Destination): string {
  return 'anima.model:' + JSON.stringify([scope.key('launch'), target.device, target.program]);
}

export function preferredModel(scope: RecoveryScope, target: Destination): string {
  const name = key(scope, target);
  let value = scope.draft(name);
  try { value ||= localStorage.getItem(name) ?? ''; } catch { /* In-memory preference only. */ }
  return value;
}

export function rememberModel(scope: RecoveryScope, target: Destination, value: string): void {
  if (!scope.active) return;
  const name = key(scope, target);
  scope.saveDraft(name, value);
  if (!validModel(value)) return;
  try {
    if (value) localStorage.setItem(name, value);
    else localStorage.removeItem(name);
  } catch { /* In-memory preference only. */ }
}
