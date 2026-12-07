export type Fields = Record<string, unknown>;

export function isRecord(value: unknown): value is Fields {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function str(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

export function oneOf<T extends string>(value: unknown, list: readonly string[]): T | null {
  return typeof value === 'string' && list.includes(value) ? (value as T) : null;
}

export function strings(value: unknown): readonly string[] | null {
  return Array.isArray(value) && value.every((each) => typeof each === 'string') ? (value as string[]) : null;
}
