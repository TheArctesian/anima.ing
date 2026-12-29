/** The client takes plain `http` from this address only (CLI-002, F-1). */
export const LOOPBACK = '127.0.0.1';
export const PAGE_PORT = 5210;
export const HUB_PORT = 5211;
export const PAGE_ORIGIN = `http://${LOOPBACK}:${String(PAGE_PORT)}`;
/** Joins the stand-in shell to its row in the hub; not a real key (CON-003). */
export const LINK_KEY = 'design-link-key';
