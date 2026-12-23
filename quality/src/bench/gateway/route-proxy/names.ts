// The public names of one measured run, and their answer.
import { pageOf } from "./visit.ts";

export const PAGE = pageOf(2048);

/** The first `count` names; each belongs to the application of the stand-in hub. */
export const publicNames = (count: number): string[] => Array.from({ length: count }, (_, at) => `app-${at}.bench.example.com`);
