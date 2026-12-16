import { localFolder } from "./files.ts";

export interface Pilot {
  engine: "ninfer" | "exl3";
  executable: string;
  model: string;
  port: number;
  key: string;
  signal?: AbortSignal;
  directory: string;
  host: boolean;
  drafts: number;
}

export function validate(input: Pilot) {
  if (input.engine !== "ninfer" && input.engine !== "exl3") throw new Error("Unsupported runner");
  if (input.drafts !== 0 && input.drafts !== 2) throw new Error("Expected zero or two drafts");
  if (input.engine === "exl3" && (input.host || input.drafts)) throw new Error("EXL3 needs device mode with no drafts");
  if (!Number.isInteger(input.port) || input.port < 1024 || input.port > 65535) throw new Error("Invalid port");
  if (!/^[a-zA-Z0-9_+/=-]{16,256}$/u.test(input.key)) throw new Error("Invalid benchmark key");
  if (process.platform !== "linux" || process.arch !== "x64") throw new Error("Expected Linux x86-64");
  localFolder(input.directory, true);
  localFolder(input.model);
}
