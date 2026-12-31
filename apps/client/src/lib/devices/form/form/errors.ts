import type { FieldError } from '$lib/hub/hub';
import type { TestOutcome } from '../connection-test';

export function errorFor(errors: readonly FieldError[], field: string): FieldError | undefined {
  return errors.find((error) => error.field === field);
}

export function inputId(field: string): string {
  return `device-${field.replaceAll('.', '-')}`;
}

export function hintId(field: string): string {
  return `${inputId(field)}-hint`;
}

export function errorId(field: string): string {
  return `${inputId(field)}-error`;
}

export function describedBy(field: string, hasHint: boolean, hasError: boolean): string | undefined {
  const ids = [...(hasHint ? [hintId(field)] : []), ...(hasError ? [errorId(field)] : [])];
  return ids.length > 0 ? ids.join(' ') : undefined;
}

const CHANGED_KEY_WARNING = 'The host key changed. Do not trust this device until you check it.';

/** DEV-013, SEC-007: the sentence for a test outcome. */
export function outcomeText(outcome: TestOutcome): string {
  switch (outcome.kind) {
    case 'ok':
      return 'Connected. Credential accepted.';
    case 'unreachable':
    case 'authFailed':
      return outcome.message;
    case 'hostKeyNew':
      return 'New host key. Check the fingerprint before you trust it.';
    case 'hostKeyChanged':
    case 'hostKeyChangedUnknown':
      return CHANGED_KEY_WARNING;
  }
}

export function isWarning(outcome: TestOutcome): boolean {
  return outcome.kind === 'hostKeyChanged' || outcome.kind === 'hostKeyChangedUnknown';
}
