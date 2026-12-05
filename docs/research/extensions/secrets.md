# Record: research pass for Secrets (XP-04), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-04 Secrets: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.4; work item [XP-04](../../work-items/extensions/XP-04.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.4 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for Secrets. It examines eight reference products for a store of global secrets
and project secrets. For each product, it records the licence or terms, how the product gives a secret to a process,
and how the product records a read.

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Section 4.4 and work item XP-04 | [extensions-plan.md](../../plans/extensions-plan.md), [XP-04](../../work-items/extensions/XP-04.md) | 2026-12-05 | SCR-001 to SCR-016, the note on SCR-012 |
| 2 | Infisical repository, licence file (API) | https://github.com/Infisical/infisical | 2026-12-05 | SPDX identifier and first line |
| 3 | Infisical CLI repository, licence file (API) | https://github.com/Infisical/cli | 2026-12-05 | SPDX identifier and first line |
| 4 | Infisical CLI reference, `docs/cli/reference.mdx` (API) | https://github.com/Infisical/infisical/blob/main/docs/cli/reference.mdx | 2026-12-05 | The `secrets-manager run` command, its flags and its names that it never sets |
| 5 | Infisical page "run" | https://infisical.com/docs/cli/commands/run | 2026-12-05 | Only a pointer to the CLI reference (No. 4) |
| 6 | Infisical audit logs | https://infisical.com/docs/documentation/platform/audit-logs | 2026-12-05 | Read events, fields of an entry, plans |
| 7 | OpenBao repository, licence file (API) | https://github.com/openbao/openbao | 2026-12-05 | SPDX identifier and title |
| 8 | OpenBao audit devices | https://openbao.org/docs/audit/ | 2026-12-05 | Device types, hashing, refusal |
| 9 | OpenBao Agent process supervisor | https://openbao.org/docs/agent-and-proxy/agent/process-supervisor/ | 2026-12-05 | Environment of a child process, restart |
| 10 | Vault repository, licence file (API) | https://github.com/hashicorp/vault | 2026-12-05 | SPDX identifier and title line |
| 11 | Vault Agent process supervisor | https://developer.hashicorp.com/vault/docs/agent-and-proxy/agent/process-supervisor | 2026-12-05 | Environment of a child process, restart |
| 12 | Vault audit devices | https://developer.hashicorp.com/vault/docs/audit | 2026-12-05 | Hashing, refusal, device types |
| 13 | SOPS repository, licence file and README (API) | https://github.com/getsops/sops | 2026-12-05 | SPDX identifier and title, key types |
| 14 | SOPS source, `cmd/sops/main.go` (API) | https://github.com/getsops/sops/blob/main/cmd/sops/main.go | 2026-12-05 | `exec-env`, `exec-file`, `--no-fifo` |
| 15 | SOPS documentation, "Advanced" (API) | https://github.com/getsops/docs | 2026-12-05 | The audit to PostgreSQL |
| 16 | SOPS documentation index | https://getsops.io/docs/ | 2026-12-05 | No detail on `exec-env` or audit; see No. 14 and No. 15 |
| 17 | Vaultwarden repository, licence file and README (API) | https://github.com/dani-garcia/vaultwarden | 2026-12-05 | SPDX identifier and title, feature list |
| 18 | Bitwarden Secrets Manager SDK repository, licence file (API) | https://github.com/bitwarden/sdk-sm | 2026-12-05 | SPDX identifier and title, the `bws` crate |
| 19 | Bitwarden Secrets Manager CLI | https://bitwarden.com/help/secrets-manager-cli/ | 2026-12-05 | `bws run`, its flags, the machine account, a server address |
| 20 | Bitwarden event logs | https://bitwarden.com/help/event-logs/ | 2026-12-05 | Event 2100 (secret accessed), plans |
| 21 | 1Password CLI, "secrets in environment variables" | https://www.1password.dev/cli/secrets-environment-variables/ | 2026-12-05 | `op run`, secret references |
| 22 | 1Password service accounts | https://www.1password.dev/service-accounts/ | 2026-12-05 | Token, usage report, rate limits |
| 23 | 1Password Go SDK repository, licence file (API) | https://github.com/1Password/onepassword-sdk-go | 2026-12-05 | SPDX identifier and title (SDK only) |
| 24 | Doppler CLI repository, licence file (API) | https://github.com/DopplerHQ/cli | 2026-12-05 | SPDX identifier and title |
| 25 | Doppler, "accessing secrets" | https://docs.doppler.com/docs/accessing-secrets | 2026-12-05 | `doppler run`, `--mount`, download |
| 26 | Doppler access logs | https://docs.doppler.com/docs/access-logs | 2026-12-05 | The read log of one secret |

## 3. Facts

### 3.1 How each product gives a secret to a process

| Product | Environment of a child process | File | Other facts |
| --- | --- | --- | --- |
| Infisical | `infisical secrets-manager run -- <command>` (alias `infisical sm run`). Secrets replace variables that the shell already set. | The CLI reference names an export of secrets to a file. | It never sets `HOME`, `PATH`, `PS1`, `PS2`, `PWD`, `EDITOR`, `XAUTHORITY`, `USER`, `TERM`, `TERMINFO`, `SHELL`, `MAIL`, or names that start with `XDG_` or `LC_`. `--watch` restarts the command when a secret changes (for local development). `--expand` resolves secret references in values; it is on by default. |
| OpenBao Agent | Process supervisor mode: `env_template` blocks and one `exec` block. The Agent starts the child after each template rendered one time. | File templates are a different mode of the Agent. | `restart_on_secret_changes` is `always` by default: the Agent restarts the child when a secret changes. |
| Vault Agent | The same process supervisor mode as OpenBao: `env_template` and `exec`. | The page says that this mode does not combine with file `template` entries. | `restart_on_secret_changes` is `always` by default. |
| SOPS | `sops exec-env <file> <command>` puts the decrypted values into the environment of a child. `--pristine` gives the child only the decrypted values. | `sops exec-file` puts the decrypted contents in a temporary file. By default this is a FIFO; `--no-fifo` uses a regular file. | SOPS encrypts files with age, PGP and several hosted key services. It is an editor of encrypted files, not a server. |
| Bitwarden Secrets Manager | `bws run -- '<command>'`. Each secret name becomes a variable name. A name that is not POSIX-compliant is still set. | Not named on the page. | `--project-id` limits the run to one project. `--no-inherit-env` drops most inherited variables and keeps `PATH`; the page says that this is not a sandbox. The CLI signs in with the access token of a machine account. `--server-url` points it at a self-hosted server. |
| 1Password | `op run` runs the command in a subprocess with the secrets as environment variables, "only for the duration of the process" (No. 21). | Not used by `op run`. | A secret reference is a URI such as `op://<vault>/<item>/<field>`. References can be in exported variables, in a `.env` file given with `--env-file`, and in templates. A service account is a token for scripts and servers; no person signs in. |
| Doppler | `doppler run -- <command>`. | `--mount` gives the secrets as a Linux named pipe, which Doppler removes when it stops. `--mount-max-reads` limits the reads. `doppler secrets download` writes a file; the page advises against plain text on disk. | |
| Vaultwarden | The README names no command that runs a process with secrets. | Not named. | The README says that Vaultwarden is a nearly complete server of the Bitwarden Client API. Its feature list does not name Secrets Manager. |

### 3.2 How each product records a read

| Product | What a read writes | Plans |
| --- | --- | --- |
| Infisical | One event for each read: `get-secret` (one secret), `get-secrets` (a folder list), `reveal-secret` (a reveal in the web client). An entry holds the actor (user ID, email and user name, or the identity ID of a machine), the IP address, the user agent and its type (`web`, `cli`), the time and the event type. Entries are append-only. Infisical can forward them to an external log system. | Paid. A self-hosted server needs an Enterprise licence for audit logs. |
| OpenBao | Audit devices (file, HTTP, syslog, socket) log each request and each response. Most strings are an HMAC-SHA256 with a salt; `log_raw` turns the hash off. If no enabled device can write the entry, OpenBao does not answer the request. | Free (open source). |
| Vault | Audit devices (file, syslog, socket) log each request and each response, with a keyed hash (HMAC-SHA256) of most strings. If no enabled device can log, Vault refuses the request. | Not verified for each edition. |
| SOPS | An optional audit to PostgreSQL when a file is decrypted: the time, the user name that SOPS runs as, and the file. The configuration has a fixed path, `/etc/sops/audit.yaml`, so that users cannot control the audit. A database role `sops` can only add entries. | Free (open source). |
| Bitwarden Secrets Manager | Event 2100 records a secret access. Other events record projects (2200 to 2203) and machine accounts (2300 to 2305). | Paid (Teams or Enterprise organization). |
| Vaultwarden | The README lists event logs under organizations. | Free (open source). |
| 1Password | A usage report shows the items that a service account accesses. Service accounts have rate limits and request quotas. | Needs an account. |
| Doppler | The access log of one secret shows each actor (user, service token, personal token, CLI token, API and other tokens), the access method, and the first and the latest read time. | The visible history depends on the plan. |

### 3.3 Points where the products touch Section 4.4

These are facts for comparison. They do not change a requirement.

- Each product with a run command gives the secrets as environment variables of a child process, as SCR-006 does.
- SOPS and Doppler also give a file (a FIFO or a named pipe). SCR-006 says that `anima run` writes no file.
- The 1Password secret reference (`op://...`) and the Infisical secret reference have the same function as the secret handle of SCR-011 and SCR-012.
- Infisical has a fixed list of names that it never sets. That list names shell variables. It does not name `LD_PRELOAD` or `NODE_OPTIONS`, which the note on SCR-012 names.
- Infisical (`--watch`) and the Agent of Vault and OpenBao restart a running command after a change. SCR-014 gives the new value to the next run.
- Infisical, Bitwarden and Doppler record a read by name and actor. Vault and OpenBao log a keyed hash of most values. SCR-007 records no value.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| Infisical | `Infisical/infisical`: SPDX `NOASSERTION`. The file has no title line; its first line is "Copyright (c) 2022 Infisical Inc.". The file names a separate licence file for `ee/` folders. `Infisical/cli`: SPDX `NOASSERTION`, the same form. Hosted service: needs an account. Read audit: paid. | Server with projects, environments and folders. The CLI fetches the secrets and starts the command. | A fixed list of names that a secret never sets. A read event that has its own name for a reveal. The user agent type in each audit entry. |
| OpenBao | `openbao/openbao`: SPDX `MPL-2.0`, title "Mozilla Public License, version 2.0". | Server; the Agent renders templates into the environment of a child. | A request fails when no audit device can write. Values in the audit log are hashed. |
| HashiCorp Vault | `hashicorp/vault`: SPDX `NOASSERTION` (GitHub shows "Other"). The licence file has the title line "Business Source License 1.1". | Server; the Agent uses the same process supervisor mode as OpenBao. | The same audit rule as OpenBao. This record does not compare the two licences. |
| SOPS | `getsops/sops`: SPDX `MPL-2.0`, title "Mozilla Public License Version 2.0". | Encrypted files in the repository; the CLI decrypts them for a child process or a FIFO. | The audit configuration has a fixed path that the user cannot change. |
| Vaultwarden | `dani-garcia/vaultwarden`: SPDX `AGPL-3.0`, title "GNU AFFERO GENERAL PUBLIC LICENSE". | Server of the Bitwarden Client API (password vault). | Plan Section 4.4 says that Secrets is not a password manager. Vaultwarden is the password manager side; the README names no secret store for programs. |
| Bitwarden Secrets Manager | `bitwarden/sdk-sm` (holds the `bws` crate): SPDX `NOASSERTION`, title "BITWARDEN SOFTWARE DEVELOPMENT KIT LICENSE AGREEMENT". Hosted service: needs an account. Event logs: paid. | Server; `bws run` with the token of a machine account. | A machine account is a separate actor in the audit log. Secrets can be named by ID when a name is not a valid variable name. |
| 1Password CLI and service accounts | CLI terms not read. `1Password/onepassword-sdk-go` (the SDK, not the CLI): SPDX `MIT`, title "MIT License". Needs an account. | Vault items; `op run` resolves references in the environment and in `.env` files. | A reference in a `.env` file is replaced only in the environment of the child, as SCR-012 does for a secret handle. |
| Doppler | `DopplerHQ/cli`: SPDX `Apache-2.0`, title "Apache License". Hosted service: needs an account. | Hosted server; `doppler run`, or a named pipe with a read limit. | A read log for each secret that shows the first and the latest read of each actor. |

## 5. Risks

- A file or a named pipe gives a value to each process of the user that opens it. SOPS and Doppler offer this way. SCR-006 does not use it.
- A run command that restarts its child on a change (Infisical `--watch`, the Agent of Vault and OpenBao) can stop a running job. SCR-014 avoids this, but a running command keeps the old value.
- The list of names that Infisical never sets protects the shell, not the loader. A list in Anima that copies it does not cover the names of the note on SCR-012.
- Vault and OpenBao write a keyed hash of most values, not only names. SCR-007 records no value; a hash of a value is a different design.
- Infisical and Bitwarden give the read audit only on paid plans. Anima records each read on each plan (SCR-007).
- The default masking of `op run` is not stated on the page read (No. 21). The note on SCR-012 asks for a mask that also covers a value split across two chunks. No page read here describes that case.

## 6. Open decisions

No open row of Section 7 names this extension. OD-E12 (Secrets on the hub) is decided.

Questions for the launch brief (ENG-012):

- Which names can a secret not set in `anima run`? Does the list include the shell names of Infisical and the loader names of the note on SCR-012?
- Does `anima run` mask values in the output of the command by default? How does it find a value that is split across two chunks?
- When a value changes (SCR-014), does `anima run` restart a running command, or does only the next run get the new value?
- Does an audit entry of a read (SCR-007) also hold the IP address and the kind of client, as Infisical records?
- Does the comparison with `.env.example` (SCR-005) or the import (SCR-008) accept secret handles in a `.env` file, as `op run --env-file` accepts `op://` references?
- OD-E33 (the route of the model gateway for cloud models) was decided by the operator on 2026-12-04. The gateway reads secrets (MGW-004). Does that answer change where the hub records a read by the gateway?

## 7. Not verified

- The edition or plan in which each Vault audit device is available.
- Whether `bws` works with a Vaultwarden server, and whether Vaultwarden records Secrets Manager events.
- The default output masking of `op run`, and the terms and licence of the `op` CLI.
- A log of all reads of a Doppler workspace (only the log of one secret was read), and which Doppler plans keep which history.
