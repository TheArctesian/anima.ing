/**
 * The checked copy of the public ACP registry (THR-351 to THR-353). Pure: `main.ts` reads the network and
 * writes the file. An entry is only words. It holds no command, argument, environment or package (THR-352).
 */

export const COPY = "crates/daemon-core/src/agents/acp-registry.json";
export const SOURCE = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";

/** Anima drives the programs of the first two itself (BOT-042), and the last is an old identifier of `opencode`. */
export const LEFT_OUT: readonly string[] = ["claude-acp", "codex-acp", "opencode-v2"];

const KINDS = ["binary", "npx", "uvx"] as const;
export type Kind = (typeof KINDS)[number];

export interface Agent {
  id: string;
  name: string;
  vendor: string;
  licence: string;
  version: string;
  /** The page of the program, for a person to read. Never the address of a download. */
  address: string;
  kinds: Kind[];
}

export interface Copy {
  source: string;
  readOn: string;
  agents: Agent[];
}

/** Each fault names the entry by its place, because the words of a refused entry can hold anything. */
export class RegistryError extends Error {
  constructor(readonly faults: string[]) {
    super(faults.join("\n"));
    this.name = "RegistryError";
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const isKind = (word: string): word is Kind => (KINDS as readonly string[]).includes(word);

const FORMS = {
  id: /^[a-z0-9][a-z0-9-]{0,63}$/,
  version: /^[0-9][0-9A-Za-z.+-]{0,63}$/,
  // Letters, marks, digits and plain signs: no control character, no change of the direction of the text and no markup.
  words: /^[\p{L}\p{M}\p{N} .,&'()+/_-]{1,80}$/u,
} as const;

function isPage(address: string): boolean {
  if (address.length > 300 || !/^[!-~]+$/.test(address) || !URL.canParse(address)) return false;
  const { protocol, username, password, port } = new URL(address);
  return protocol === "https:" && username === "" && password === "" && port === "";
}

function faultsOf(agent: Agent): string[] {
  const faults: string[] = [];
  if (!FORMS.id.test(agent.id)) faults.push("the identifier has a wrong form");
  if (!FORMS.version.test(agent.version)) faults.push("the version has a wrong form");
  for (const field of ["name", "vendor", "licence"] as const) {
    if (!FORMS.words.test(agent[field])) faults.push(`the ${field} has a wrong form`);
  }
  if (!isPage(agent.address)) faults.push("the address is not a plain https address");
  if (agent.kinds.length === 0 || !agent.kinds.every(isKind)) faults.push("the kind is not known");
  return faults;
}

/** What is wrong with the entries; none for a good copy. */
export function check(agents: readonly Agent[]): string[] {
  const seen = new Set<string>();
  return agents.flatMap((agent, at) => {
    const faults = faultsOf(agent);
    if (seen.has(agent.id)) faults.push("the identifier is there twice");
    seen.add(agent.id);
    return faults.map((fault) => `entry ${String(at + 1)}: ${fault}`);
  });
}

/** An author without the mail address that some entries carry: a person did not give it to us. */
function vendorOf(authors: unknown, name: string): string {
  const named = (Array.isArray(authors) ? authors : [])
    .filter((author) => typeof author === "string")
    .map((author) => author.replace(/<[^<>]*@[^<>]*>/g, "").trim())
    .filter((author) => author !== "" && !author.includes("@"));
  return named.length === 0 ? name : named.join(", ");
}

function agentOf(entry: unknown): Agent {
  const from = isRecord(entry) ? entry : {};
  const text = (field: string): string => {
    const value = from[field];
    return typeof value === "string" ? value.trim() : "";
  };
  const distribution = from["distribution"];
  return {
    id: text("id"),
    name: text("name"),
    vendor: vendorOf(from["authors"], text("name")),
    licence: text("license"),
    version: text("version"),
    address: text("website") || text("repository"),
    // `check` refuses a kind that is not known, so the type is true for each entry that is kept.
    kinds: Object.keys(isRecord(distribution) ? distribution : {}).sort() as Kind[],
  };
}

const byId = (a: Agent, b: Agent): number => (a.id < b.id ? -1 : 1);

/** The entries to keep from the text of the registry. One wrong entry refuses the whole text: a person looks at it first. */
export function agentsFrom(registry: unknown): Agent[] {
  const listed = isRecord(registry) ? registry["agents"] : undefined;
  if (!isRecord(registry) || !Array.isArray(listed) || listed.length === 0) throw new RegistryError(["the registry holds no list of agents"]);
  const version = registry["version"];
  if (typeof version !== "string" || !version.startsWith("1.")) throw new RegistryError(["the form of the registry is not version 1"]);
  const agents = listed.map(agentOf);
  const faults = check(agents);
  if (faults.length > 0) throw new RegistryError(faults);
  return agents.filter((agent) => !LEFT_OUT.includes(agent.id)).sort(byId);
}

export function copyText(agents: Agent[], readOn: string): string {
  const copy: Copy = { source: SOURCE, readOn, agents };
  return `${JSON.stringify(copy, null, 2)}\n`;
}
