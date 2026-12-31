/**
 * The checked copy of the public ACP registry (THR-351 to THR-353). Pure: `main.ts` reads the network and
 * writes the file. An entry is only words. It holds no command, argument, environment or package (THR-352).
 */

export const COPY = "crates/daemon-core/src/agents/acp-registry.json";
export const SOURCE = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";

/** Anima drives the programs of the first two itself (BOT-042), and the last is an old identifier of `opencode`. */
export const LEFT_OUT: readonly string[] = ["claude-acp", "codex-acp", "opencode-v2"];

/** Names that Anima uses for its own programs: an entry with one of them could pass for it. */
export const RESERVED: readonly string[] = ["claude", "claude-code", "codex", "grok"];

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
  // Only plain ASCII: a person who reads the difference sees each character, and no letter looks like a different one.
  words: /^[A-Za-z0-9][A-Za-z0-9 .,&'()+/_-]{0,79}$/,
} as const;

/** Endings that name a computer of the own network of a person. */
const PRIVATE_HOST = /\.(local|lan|internal|localhost|home\.arpa)$/;

/** A page of a public host name, in the one spelling that each reader of addresses understands in the same way. */
function isPage(address: string): boolean {
  if (address.length > 300 || address.includes("@") || !URL.canParse(address)) return false;
  const { protocol, port, hostname, href } = new URL(address);
  const named = /^([a-z0-9-]+\.)+[a-z][a-z0-9-]*$/.test(hostname) && !PRIVATE_HOST.test(hostname);
  return protocol === "https:" && port === "" && named && (href === address || href === `${address}/`);
}

function faultsOf(agent: Agent): string[] {
  const faults: string[] = [];
  if (!FORMS.id.test(agent.id)) faults.push("the identifier has a wrong form");
  if (RESERVED.includes(agent.id)) faults.push("the identifier is one of Anima");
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

const isText = (value: unknown): value is string => typeof value === "string";
const MAIL = /^[^\s@]+@[^\s@]+$/;

/**
 * The authors without the mail address that some entries carry: a person did not give it to us. No author, or only a mail
 * address, gives the name of the program. Authors of a wrong form give no word, which `check` refuses.
 */
function vendorOf(authors: unknown, name: string): string {
  if (authors === undefined) return name;
  if (!Array.isArray(authors) || !authors.every(isText)) return "";
  const named = authors.map((author) => author.replace(/<[^<>]*@[^<>]*>/g, "").trim()).filter((author) => author !== "" && !MAIL.test(author));
  return named.length === 0 ? name : named.join(", ");
}

function agentOf(entry: unknown): Agent {
  const from = isRecord(entry) ? entry : {};
  const text = (field: string): string => {
    const value = from[field];
    return isText(value) ? value.trim() : "";
  };
  const distribution = from["distribution"];
  return {
    id: text("id"),
    name: text("name"),
    vendor: vendorOf(from["authors"], text("name")),
    licence: text("license"),
    version: text("version"),
    address: from["website"] === undefined ? text("repository") : text("website"),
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
