import { config } from 'zod/v4/core';

/**
 * The OpenUI parser of Chat brings Zod, which tries `new Function` to see if it may compile its checks. The policy of the hub refuses
 * that and reports a violation (SEC-001), so Zod must not try. Import this before the parser: Zod tries when a schema is made.
 */
config({ jitless: true });
