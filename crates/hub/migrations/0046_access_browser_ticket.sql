-- The gateway of the hosted hubs ends the session that it opened (hosted-mode.md HMD-062, SF-236):
-- the hash of the spent one-time ticket stays with the browser token, so the ticket names that
-- one session. The ticket opens nothing any more, and it is never stored.
alter table access.api_tokens
    add column browser_ticket_hash bytea null unique
        check (octet_length(browser_ticket_hash) = 32);

comment on column access.api_tokens.browser_ticket_hash is
    'SHA-256 of the spent browser ticket that this token was given for; it can only end the token (HMD-062).';
