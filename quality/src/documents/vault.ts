import type { Violation } from "../report.ts";
import type { Document } from "./documents.ts";

/**
 * A folder of the business vault, or the name of its repository. The vault holds this repository
 * as a read-only copy in `Product/anima/`; a link of the vault in that form is not a vault path.
 */
const VAULT_PATH = /\banima-bis\b|\b(?:Company|Council|Funding|Market)\/|\bProduct\/(?!anima\/)[A-Z]/g;

/** PLN-024: a public document names a note of the private vault by its title only. */
export function vaultPaths(documents: Document[]): Violation[] {
  return documents.flatMap((document) =>
    document.text.split("\n").flatMap((line, index) =>
      [...line.matchAll(VAULT_PATH)].map((match) => ({
        path: document.path,
        signal: "vault-path",
        detail: `line ${String(index + 1)}: ${match[0]} (name the vault note by its title)`,
      })),
    ),
  );
}
