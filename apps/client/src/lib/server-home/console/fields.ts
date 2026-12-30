/** Typed reads of an unknown JSON value. A wrong value stops the parse with its path, never with its text (LOG-007). */
export class Refused extends Error {
  constructor(readonly path: string) {
    super('The home of the console does not keep its shape.');
  }
}

export type Reader<T> = (value: unknown, path: string) => T;

const MOST_TEXT = 256;

export type Fields = Readonly<Record<string, unknown>>;

export const fields: Reader<Fields> = (value, path) => {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) throw new Refused(path);
  return value as Fields;
};

export const text: Reader<string> = (value, path) => {
  if (typeof value !== 'string' || value === '' || value.length > MOST_TEXT) throw new Refused(path);
  return value;
};

export const code: Reader<string> = (value, path) => {
  if (typeof value !== 'string' || !/^[a-z0-9][a-z0-9_.-]{0,63}$/.test(value)) throw new Refused(path);
  return value;
};

export const flag: Reader<boolean> = (value, path) => {
  if (typeof value !== 'boolean') throw new Refused(path);
  return value;
};

/** A size, a percentage or a temperature that is not below zero. */
export const amount: Reader<number> = (value, path) => {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) throw new Refused(path);
  return value;
};

export const degrees: Reader<number> = (value, path) => {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw new Refused(path);
  return value;
};

export const percent: Reader<number> = (value, path) => {
  const found = amount(value, path);
  if (found > 100) throw new Refused(path);
  return found;
};

export const whole: Reader<number> = (value, path) => {
  const found = amount(value, path);
  if (!Number.isSafeInteger(found)) throw new Refused(path);
  return found;
};

export function oneOf<const T extends string>(names: readonly T[]): Reader<T> {
  return (value, path) => {
    const found = names.find((name) => name === value);
    if (found === undefined) throw new Refused(path);
    return found;
  };
}

/** A member that is absent is not known, the same as null. */
export function orNull<T>(read: Reader<T>): Reader<T | null> {
  return (value, path) => (value === null || value === undefined ? null : read(value, path));
}

export function listOf<T>(read: Reader<T>, most: number): Reader<readonly T[]> {
  return (value, path) => {
    if (!Array.isArray(value) || value.length > most) throw new Refused(path);
    return value.map((each: unknown, index) => read(each, `${path}[${String(index)}]`));
  };
}

/** An object whose members are read by name; a member that is not named here is ignored. */
export function shape<T>(readers: { readonly [Name in keyof T]: Reader<T[Name]> }): Reader<T> {
  return (value, path) => {
    const found = fields(value, path);
    const names = Object.keys(readers) as (keyof T & string)[];
    return Object.fromEntries(names.map((name) => [name, readers[name](found[name], `${path}.${name}`)])) as T;
  };
}
