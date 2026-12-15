// The flags of the sub-commands: `--name value` pairs (pure).

export function valueOf(args: string[], flag: string): string | undefined {
  const at = args.indexOf(flag);
  return at === -1 ? undefined : args[at + 1];
}

export function numberOf(args: string[], flag: string, fallback: number): number {
  const value = valueOf(args, flag);
  return value === undefined ? fallback : Number(value);
}
