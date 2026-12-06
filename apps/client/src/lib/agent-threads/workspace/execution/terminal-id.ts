export function terminalIdentifier(value: unknown): value is string {
  return typeof value === 'string' && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/u.test(value) && value !== '00000000-0000-0000-0000-000000000000';
}
