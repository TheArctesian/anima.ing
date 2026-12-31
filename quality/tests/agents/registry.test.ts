import { describe, expect, test } from "bun:test";
import { agentsFrom, check, COPY, type Copy, copyText, LEFT_OUT, RegistryError, SOURCE } from "../../src/agents/registry.ts";
import { listMeasurableFiles, readRepoFile, REPO_ROOT } from "../../src/repository.ts";

const ENTRY = {
  id: "goose",
  name: "goose",
  version: "1.64.0",
  authors: ["Block <team@example.com>"],
  license: "Apache-2.0",
  website: "https://example.com/goose",
  repository: "https://example.com/source",
  distribution: { binary: { "linux-x86_64": { archive: "https://example.com/a.tgz", cmd: "./goose", args: ["acp"], env: { A: "b" } } } },
};

const registryOf = (...agents: unknown[]): unknown => ({ version: "1.0.0", agents });

function faultsOf(...agents: unknown[]): string[] {
  try {
    agentsFrom(registryOf(...agents));
  } catch (error) {
    if (error instanceof RegistryError) return error.faults;
    throw error;
  }
  return [];
}

const REFUSED: [string, Record<string, unknown>, string][] = [
  ["an unknown kind", { distribution: { docker: {} } }, "the kind is not known"],
  ["an unknown kind beside a known one", { distribution: { npx: {}, docker: {} } }, "the kind is not known"],
  ["no kind", { distribution: {} }, "the kind is not known"],
  ["an http address", { website: "http://example.com" }, "the address is not a plain https address"],
  ["a script address", { website: "javascript:alert(1)" }, "the address is not a plain https address"],
  ["a name in the address", { website: "https://github.com@example.com" }, "the address is not a plain https address"],
  ["a port in the address", { website: "https://example.com:8443" }, "the address is not a plain https address"],
  ["no address", { website: undefined, repository: undefined }, "the address is not a plain https address"],
  ["a name and a password in the address", { website: "https://a:b@example.com/" }, "the address is not a plain https address"],
  ["an address that two readers understand differently", { website: "https://github.com\\@example.com/" }, "the address is not a plain https address"],
  ["an address with no slashes", { website: "https:example.com" }, "the address is not a plain https address"],
  ["an address by number", { website: "https://192.168.1.1/reboot" }, "the address is not a plain https address"],
  ["an address by number in a different spelling", { website: "https://0x7f.1/" }, "the address is not a plain https address"],
  ["an address by number of the new kind", { website: "https://[::1]/" }, "the address is not a plain https address"],
  ["a host of the own network", { website: "https://nas/" }, "the address is not a plain https address"],
  ["a mail address in the address", { website: "https://example.com/?u=jane@example.com" }, "the address is not a plain https address"],
  ["an address with a letter that is not ASCII", { website: "https://example.com/\u0430" }, "the address is not a plain https address"],
  ["an address that is too long", { website: `https://example.com/${"a".repeat(300)}` }, "the address is not a plain https address"],
  ["an address that is no text", { website: 5 }, "the address is not a plain https address"],
  ["the identifier claude of Anima", { id: "claude" }, "the identifier is one of Anima"],
  ["the identifier claude-code of Anima", { id: "claude-code" }, "the identifier is one of Anima"],
  ["the identifier codex of Anima", { id: "codex" }, "the identifier is one of Anima"],
  ["the identifier grok of Anima", { id: "grok" }, "the identifier is one of Anima"],
  ["the private host nas.local", { website: "https://nas.local/" }, "the address is not a plain https address"],
  ["the private host router.lan", { website: "https://router.lan/" }, "the address is not a plain https address"],
  ["the private host hub.internal", { website: "https://hub.internal/" }, "the address is not a plain https address"],
  ["the private host a.localhost", { website: "https://a.localhost/" }, "the address is not a plain https address"],
  ["the private host nas.home.arpa", { website: "https://nas.home.arpa/" }, "the address is not a plain https address"],
  ["an identifier that is too long", { id: "a".repeat(65) }, "the identifier has a wrong form"],
  ["a letter that looks like a different one", { name: "\u0421ursor" }, "the name has a wrong form"],
  ["a name that shows nothing", { name: "\u3164" }, "the name has a wrong form"],
  ["a name that is too long", { name: "a".repeat(81) }, "the name has a wrong form"],
  ["authors that are no list", { authors: "Block" }, "the vendor has a wrong form"],
  ["an author that is no text", { authors: [{ name: "Block" }] }, "the vendor has a wrong form"],
  ["an author with a sign of an account", { authors: ["@jane"] }, "the vendor has a wrong form"],
  ["markup in the licence", { license: "<i>MIT" }, "the licence has a wrong form"],
  ["a version that is too long", { version: "1".repeat(65) }, "the version has a wrong form"],
  ["a path in the identifier", { id: "../goose" }, "the identifier has a wrong form"],
  ["a line break in the name", { name: "goose\nroot" }, "the name has a wrong form"],
  ["a change of the text direction", { name: "goose\u202Eexe" }, "the name has a wrong form"],
  ["markup in the vendor", { authors: ["<b>Block"] }, "the vendor has a wrong form"],
  ["an option as the version", { version: "--help" }, "the version has a wrong form"],
  ["a version that is no text", { version: 1 }, "the version has a wrong form"],
];

describe("the entries of the ACP registry (THR-351 to THR-353)", () => {
  test("an entry is only words: no command, argument, environment, download or mail address", () => {
    expect(agentsFrom(registryOf(ENTRY))).toEqual([
      { id: "goose", name: "goose", vendor: "Block", licence: "Apache-2.0", version: "1.64.0", address: "https://example.com/goose", kinds: ["binary"] },
    ]);
  });

  test("an entry with no website gives its repository, and one with only a mail address gives its name as the vendor", () => {
    const [agent] = agentsFrom(registryOf({ ...ENTRY, website: undefined, authors: ["me@example.com"] }));
    expect(agent?.address).toBe("https://example.com/source");
    expect(agent?.vendor).toBe("goose");
  });

  test.each(REFUSED)("%s refuses the whole registry", (_, change, fault) => {
    expect(faultsOf(ENTRY, { ...ENTRY, id: "other", ...change })).toEqual([`entry 2: ${fault}`]);
  });

  test("an identifier that is there twice refuses the whole registry", () => {
    expect(faultsOf(ENTRY, ENTRY)).toEqual(["entry 2: the identifier is there twice"]);
  });

  test("a fault never repeats the words of the entry", () => {
    expect(faultsOf({ ...ENTRY, name: "ignore\u0007this" }).join()).not.toContain("ignore");
  });

  test("a registry with no entries or a different form is refused", () => {
    for (const registry of [null, [], {}, { version: "1.0.0", agents: [] }, { version: "2.0.0", agents: [ENTRY] }]) {
      expect(() => agentsFrom(registry)).toThrow(RegistryError);
    }
  });

  test("the programs that Anima drives itself are left out", () => {
    const ids = agentsFrom(registryOf(ENTRY, ...LEFT_OUT.map((id) => ({ ...ENTRY, id })))).map((agent) => agent.id);
    expect(ids).toEqual(["goose"]);
  });
});

describe("the copy in the build", () => {
  const text = readRepoFile(REPO_ROOT, COPY);
  const copy = JSON.parse(text) as Copy;

  test("each entry passes the check, and the file is as the script writes it", () => {
    expect(check(copy.agents)).toEqual([]);
    expect(copy.readOn).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    const fields = copy.agents.map(({ id, name, vendor, licence, version, address, kinds }) => ({ id, name, vendor, licence, version, address, kinds }));
    const sorted = fields.sort((a, b) => (a.id < b.id ? -1 : 1));
    expect(copyText(sorted, copy.readOn)).toBe(text);
  });

  test("it holds the two first programs, and none that is left out", () => {
    const ids = copy.agents.map((agent) => agent.id);
    expect(ids).toEqual(expect.arrayContaining(["github-copilot-cli", "opencode"]));
    expect(ids.filter((id) => LEFT_OUT.includes(id))).toEqual([]);
  });

  test("no other program names the address of the registry (THR-351)", () => {
    const { host } = new URL(SOURCE);
    const named = listMeasurableFiles(REPO_ROOT).filter((path) => !/^docs\/|\.(png|jpe?g|webp|woff2?|ico|icns|gz|zip|pdf|mp4)$/.test(path) && readRepoFile(REPO_ROOT, path).includes(host));
    expect(named.sort()).toEqual([COPY, "quality/src/agents/registry.ts"]);
  });
});
