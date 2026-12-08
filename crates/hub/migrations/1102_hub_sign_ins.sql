-- The copies of the sign-ins of agent programs that the hub keeps for the bots that run on the hub
-- (range 1100-1119; THR-264, the exception of BOT-020 by R-NEW-codev6d; task TH204 of
-- docs/proposals/agent-threads.md). One copy for each program, copied from one node.
--
-- The sign-in is sealed with the credential key of the hub (the `Vault` of
-- crates/hub/src/fleet/credentials/vault.rs, XChaCha20-Poly1305, SEC-003) under the context
-- `bots.hub_sign_ins:<program>:<device_id>`, so a value that is moved to a different program or
-- node does not open. No column holds a path, an account or an address of the sign-in.
-- The backup (deploy/backup/backup.sh) leaves the rows of this table out: a backup that leaves
-- the hub holds no copy of a sign-in. After a restore each bot on the hub is Broken with
-- HUB_SIGN_IN_MISSING until the person copies the sign-in again.
-- No foreign key to the device: the copy stays when the node is deleted, as K1 names only the
-- node it came from; `removeHubAgentSignIn` deletes it.
create table bots.hub_sign_ins (
    program    text        primary key check (program in ('claude_code', 'codex')),
    device_id  uuid        not null,
    copied_at  timestamptz not null,
    key_id     text        not null check (char_length(key_id) between 1 and 255),
    nonce      bytea       not null check (octet_length(nonce) = 24),
    ciphertext bytea       not null check (octet_length(ciphertext) between 17 and 65552)
);
