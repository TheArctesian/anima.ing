import { afterAll, beforeEach, describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { BACKUP, DATABASE, RESTORE_CHECK, backUp, createDatabase, owner, shimDirectory, backupFiles, resetSample, run, state, tearDownSample, toolDirectory } from "./backup-fixture.ts";
import { finish } from "./finished-process.ts";
import { seedThresholdRows, thresholdTables } from "./backup/threshold.ts";

if (process.platform !== "win32") beforeEach(resetSample);
if (process.platform !== "win32") afterAll(tearDownSample);

function writeOld(stamp: string): string {
  const path = join(state.backupDir, `anima-${stamp}.dump`);
  writeFileSync(path, "old");
  writeFileSync(`${path}.counts`, "old");
  return path;
}

function utcStamp(daysAgo: number): string {
  return new Date(Date.now() - daysAgo * 86_400_000).toISOString().replace(/[-:]|\.\d+/g, "");
}

describe.skipIf(process.platform === "win32")("backup.sh files (DB-007, VPS-006)", () => {
  test("DB-007: one dump and one counts manifest are written, both mode 0600, no partial file stays", async () => {
    const path = await backUp();
    expect(backupFiles(".dump")).toEqual([path.split("/").pop() ?? ""]);
    expect(path).toMatch(/anima-\d{8}T\d{6}Z\.dump$/);
    for (const file of [path, `${path}.counts`]) expect(statSync(file).mode & 0o777).toBe(0o600);
    expect(readdirSync(state.backupDir).filter((name) => name.includes(".partial"))).toEqual([]);
  });

  test("DB-007: the manifest holds table names and counts only", async () => {
    const path = await backUp();
    const lines = readFileSync(`${path}.counts`, "utf8").trim().split("\n");
    expect(lines).toContain("devices.devices 2");
    expect(lines).toContain("events.audit_log 2");
    for (const line of lines) expect(line).toMatch(/^[a-z_.0-9]+ \d+$/);
    expect(readFileSync(`${path}.counts`, "utf8")).not.toContain("nas");
  });

  test("DB-007: a row written between the snapshot and the dump is in neither, so the drill still passes", async () => {
    const real = join(toolDirectory(), "pg_dump");
    const shim = shimDirectory(
      "pg_dump",
      `psql -X -q -U anima_owner -d ${DATABASE} -c "insert into devices.device_tags values ('00000000-0000-0000-0000-0000000000a2', 'late')"\nexec "${real}" "$@"`,
    );
    const path = await backUp({}, shim);
    expect(readFileSync(`${path}.counts`, "utf8")).toContain("devices.device_tags 1\n");
    expect((await run(RESTORE_CHECK, [path])).exitCode).toBe(0);
  });

  test("TH204, TH255: the dump keeps the tables of the sign-ins and none of their rows, and the drill still passes", async () => {
    const marker = "zq-sign-in-marker-5521";
    await owner(`insert into bots.hub_sign_ins values ('codex', '00000000-0000-0000-0000-0000000000a1', now(),
      'key-1', decode(repeat('00', 24), 'hex'), convert_to('${marker}', 'UTF8'))`);
    const account = "00000000-0000-0000-0000-0000000000b1";
    await owner(`insert into bots.agent_accounts (id, program, label, kind, added_at, signed_in_at)
      values ('${account}', 'codex', 'Account 1', 'hub_sign_in', now(), now())`);
    await owner(`insert into bots.agent_account_values (account_id, key_id, nonce, ciphertext)
      values ('${account}', 'key-1', decode(repeat('00', 24), 'hex'), convert_to('${marker}', 'UTF8'))`);
    const path = await backUp();
    const listed = await finish([join(toolDirectory(), "pg_restore"), "--list", path]);
    for (const table of ["hub_sign_ins", "agent_account_values"]) {
      expect(listed.stdout).toContain(`TABLE bots ${table} `);
      expect(listed.stdout).not.toContain(`TABLE DATA bots ${table} `);
    }
    const plain = await finish([join(toolDirectory(), "pg_restore"), "-f", "-", path]);
    expect(plain.exitCode).toBe(0);
    const hex = Buffer.from(marker).toString("hex");
    expect(plain.stdout).not.toContain(marker);
    expect(plain.stdout).not.toContain(hex);
    const counts = readFileSync(`${path}.counts`, "utf8");
    expect(counts).not.toContain("hub_sign_ins");
    expect(counts).not.toContain("agent_account_values");
    expect(counts).toContain("bots.agent_accounts 1\n");
    expect((await run(RESTORE_CHECK, [path])).exitCode).toBe(0);
  });

  test("DB-007: the backup folder is created with mode 0700", async () => {
    const nested = join(state.backupDir, "new");
    await backUp({ ANIMA_BACKUP_DIR: nested });
    expect(statSync(nested).mode & 0o777).toBe(0o700);
  });
});

test.skipIf(process.platform === "win32")("H125: the dump keeps threshold schemas but leaves fixture authority and evidence behind", async () => {
  await seedThresholdRows();
  const path = await backUp();
  const listed = await finish([join(toolDirectory(), "pg_restore"), "--list", path]);
  expect(listed.exitCode).toBe(0);
  const counts = readFileSync(`${path}.counts`, "utf8");
  expect(counts).toContain("access.api_tokens 1");
  expect(counts).toContain("checks.threshold_rules 1");
  for (const table of thresholdTables) {
    expect(counts).not.toContain(table);
    expect(listed.stdout).toContain(`TABLE ${table.replace(".", " ")} anima_owner`);
    expect(listed.stdout).not.toContain(`TABLE DATA ${table.replace(".", " ")} anima_owner`);
  }
  expect((await run(RESTORE_CHECK, [path])).exitCode).toBe(0);
});

describe.skipIf(process.platform === "win32")("backup.sh failures (DB-007)", () => {
  test("DB-007: a failing pg_dump leaves no dump, removes a stale partial file and exits non-zero", async () => {
    writeFileSync(join(state.backupDir, "anima-20000101T000000Z.dump.partial"), "half a dump");
    const result = await run(BACKUP, [], { ANIMA_DB_NAME: "no_such_database" });
    expect(result.exitCode).not.toBe(0);
    expect(readdirSync(state.backupDir).filter((name) => !name.startsWith(".lock"))).toEqual([]);
  });

  test("DB-007: a pg_dump that exits 0 and writes garbage leaves no dump", async () => {
    const shim = shimDirectory("pg_dump", "echo garbage");
    const result = await run(BACKUP, [], {}, shim);
    expect(result.exitCode).not.toBe(0);
    expect(backupFiles(".dump")).toEqual([]);
    expect(backupFiles(".counts")).toEqual([]);
  });

  test("DB-007: a pg_dump that exits 3 gives exactly one stderr line, with no shell job message", async () => {
    const shim = shimDirectory("pg_dump", "exit 3");
    const result = await run(BACKUP, [], {}, shim);
    expect(result.exitCode).not.toBe(0);
    expect(result.stderr).toBe("backup.sh: pg_dump failed\n");
    expect(backupFiles(".dump")).toEqual([]);
  });

  test("DB-007: a bad ANIMA_BACKUP_KEEP_DAYS fails before any dump is made", async () => {
    const result = await run(BACKUP, [], { ANIMA_BACKUP_KEEP_DAYS: "abc" });
    expect(result.exitCode).not.toBe(0);
    expect(readdirSync(state.backupDir)).toEqual([]);
  });

  test("VPS-006: a failing backup prunes nothing", async () => {
    const old = writeOld("20000101T000000Z");
    expect((await run(BACKUP, [], { ANIMA_DB_NAME: "no_such_database" })).exitCode).not.toBe(0);
    expect(existsSync(old)).toBe(true);
  });

  test("DB-007: a second run while the lock folder exists fails and leaves the lock", async () => {
    mkdirSync(join(state.backupDir, ".lock.d"));
    const result = await run(BACKUP, [], { ANIMA_BACKUP_LOCK: "folder" });
    expect(result.exitCode).not.toBe(0);
    expect(result.stderr).toContain("another backup");
    expect(existsSync(join(state.backupDir, ".lock.d"))).toBe(true);
  });

  test("DB-007: when flock refuses the lock, no backup runs", async () => {
    const result = await run(BACKUP, [], {}, shimDirectory("flock", "exit 1"));
    expect(result.exitCode).not.toBe(0);
    expect(result.stderr).toContain("another backup is running");
    expect(backupFiles(".dump")).toEqual([]);
  });

  test("DB-007: an empty database gives no dump", async () => {
    await createDatabase("anima_backup_test_empty");
    const result = await run(BACKUP, [], { ANIMA_DB_NAME: "anima_backup_test_empty" });
    expect(result.exitCode).not.toBe(0);
    expect(result.stderr).toContain("no tables");
    expect(backupFiles(".dump")).toEqual([]);
    expect(backupFiles(".counts")).toEqual([]);
  });

  test("DB-007: a good run frees the lock folder", async () => {
    await backUp({ ANIMA_BACKUP_LOCK: "folder" });
    expect(existsSync(join(state.backupDir, ".lock.d"))).toBe(false);
  });
});

describe.skipIf(process.platform === "win32")("backup.sh pruning (VPS-006)", () => {
  test("VPS-006: pruning goes by the time in the name and removes dump and manifest together", async () => {
    const old = writeOld("20000101T000000Z");
    const recent = writeOld(utcStamp(1));
    const path = await backUp({ ANIMA_BACKUP_KEEP_DAYS: "14" });
    expect(existsSync(old) || existsSync(`${old}.counts`)).toBe(false);
    expect(existsSync(recent) && existsSync(`${recent}.counts`)).toBe(true);
    expect(existsSync(path) && existsSync(`${path}.counts`)).toBe(true);
  });

  test.each(["anima-.dump", "anima-1.dump", "anima-2000.restored.dump", "anima-20000101T000000Z.dump.bak"])(
    "VPS-006: pruning leaves %s alone",
    async (name) => {
      writeFileSync(join(state.backupDir, name), "mine");
      await backUp({ ANIMA_BACKUP_KEEP_DAYS: "0" });
      expect(existsSync(join(state.backupDir, name))).toBe(true);
    },
  );
});
