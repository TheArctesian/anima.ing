// The shape of one sub-command of the harness: the repository root and its arguments in, an exit code out.
export type Command = (root: string, args: string[]) => number | Promise<number>;
