import type { RecoveryScope } from '../../../mobile/remote/recovery';
import type { Destination } from '../phone';

// Same alphabet and byte limit as drive::Model. The provider still checks availability.
export function validModel(value: string): boolean {
  if (value.startsWith('@')) return value.length <= 255 && /^@(ollama|lmstudio)\/[a-zA-Z0-9][a-zA-Z0-9._:/-]*$/.test(value);
  return value === '' || /^(?!-)[a-zA-Z0-9._[\]-]{1,64}$/.test(value);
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
