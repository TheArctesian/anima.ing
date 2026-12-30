// The public names of one measured run, and their answer.
import { pageOf } from "./visit.ts";

export const PAGE = pageOf(2048);

/** The name of a certificate that is good for each public name. */
export const ANY_NAME = "*.bench.example.com";

/** The time in which the proxy makes its TLS configuration from the table and opens its streams. */
export const REST_MS = 100;

export const FIRST_NAME = "app-0.bench.example.com";

/** The first `count` names; each belongs to the application of the stand-in hub. */
export const publicNames = (count: number): string[] => Array.from({ length: count }, (_, at) => `app-${at}.bench.example.com`);
