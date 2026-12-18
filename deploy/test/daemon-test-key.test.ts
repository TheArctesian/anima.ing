// R-900: a daemon of a release never holds the public key of a disposable test machine.
// The feature `test-release-key` adds it; these tests prove that no release path can turn it on and
// that the build of a release refuses a program that holds its mark.
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");
const read = (...path: string[]): string => readFileSync(join(ROOT, ...path), "utf8");
const FEATURE = "test-release-key";
const MARK = "anima-daemon-test-release-key";

describe("the test release key of the daemon", () => {
  test("a release build of the daemon refuses the feature at compile time", () => {
    const verify = read("crates", "daemon", "src", "update", "verify.rs");
    expect(verify).toContain(`#[cfg(all(feature = "${FEATURE}", not(debug_assertions)))]\ncompile_error!(`);
    expect(verify).toContain(`b"${MARK}"`);
  });

  test("no release profile turns the debug assertions on", () => {
    const manifests = [read("Cargo.toml"), read("crates", "daemon", "Cargo.toml")];
    for (const manifest of manifests) {
      expect(manifest).not.toMatch(/\[profile\.release[^\]]*\][^[]*debug-assertions\s*=\s*true/);
    }
  });

  test("the feature is off by default and no workflow or build script names it", () => {
    const manifest = read("crates", "daemon", "Cargo.toml");
    const defaults = /^default\s*=\s*\[([^\]]*)\]/m.exec(manifest)?.[1] ?? "";
    expect(defaults).not.toContain(FEATURE);
    const workflows = join(".github", "workflows");
    const paths = [
      ...readdirSync(join(ROOT, workflows)).map((name) => join(workflows, name)),
      ...readdirSync(join(ROOT, "deploy", "bin")).map((name) => join("deploy", "bin", name)),
    ];
    for (const path of paths) {
      const text = readFileSync(join(ROOT, path), "utf8");
      expect({ path, names: text.includes(FEATURE) && !text.includes(MARK) }).toEqual({ path, names: false });
      expect({ path, all: /cargo build[^\n]*--all-features/.test(text) }).toEqual({ path, all: false });
      // `debug_assertions` is the guard of verify.rs; a release path must never turn it on.
      expect({ path, assertions: /DEBUG_ASSERTIONS|debug-assertions/.test(text) }).toEqual({ path, assertions: false });
    }
  });

  test("the build script refuses the feature in a release profile", () => {
    const build = read("crates", "daemon", "build.rs");
    expect(build).toContain(`std::env::var_os("CARGO_FEATURE_TEST_RELEASE_KEY")`);
    expect(build).toContain(`std::env::var("PROFILE").as_deref() == Ok("release")`);
  });

  test("the build of a release refuses a daemon that holds the mark", () => {
    const build = read("deploy", "bin", "daemon-build");
    expect(build).toContain(`grep -qa '${MARK}' "$FOLDER/anima-daemon"`);
    expect(build).toContain("cargo build --release --locked --package anima-daemon --bin anima-daemon)");
  });
});
