// The files that a browser with an empty cache asks for on its first visit, read out of the client build (pure): the page, what it links, the
// route `/devices` with its chunks and styles, and the fonts that the first paint waits for. `/` only redirects to `/devices` (NAV-004).
const ROUTE = "/devices";
/** The four faces of `apps/client/src/lib/typeface/first-paint.ts` for the typefaces that a new person has. */
const FIRST_PAINT_FONT = /url\(([^)]*\/)?(IBMPlex(?:Sans-(?:ExtraLight|Regular|Medium)|Mono-Regular)\.[^)/]+\.woff2)\)/g;

export class UnreadableBuild extends Error {}

function found(match: RegExpExecArray | null, what: string): string {
  const text = match?.[1];
  if (text === undefined) throw new UnreadableBuild(`bench: the client build has no ${what}`);
  return text;
}
const absolute = (path: string): string => new URL(path, "http://hub/_app/immutable/entry/").pathname;

/** The files that `index.html` links. */
export function linkedFiles(index: string): string[] {
  return [...index.matchAll(/<link[^>]*\shref="([^"]+)"/g)].map((match) => match[1] ?? "").filter((path) => !path.includes("apple-touch-icon"));
}
/** The files of the route node `node`, from the import with its list of dependencies in the entry `app.js`. */
function nodeFiles(app: string, node: string): string[] {
  const names = JSON.parse(`[${found(/m\.f\|\|\(m\.f=\[([^\]]*)\]/.exec(app), "list of files")}]`) as string[];
  const file = found(new RegExp(`import\\(\`(\\.\\./nodes/${node}\\.[^\`]+)\``).exec(app), `file of node ${node}`);
  const from = app.slice(app.indexOf(`import(\`${file}`));
  const wanted = JSON.parse(`[${found(/^[^[]*\[([\d,]*)\]/.exec(from), `list of node ${node}`)}]`) as number[];
  return [file, ...wanted.map((at) => names[at] ?? "")].map(absolute);
}
/** The files of `/` and of `/devices`, from the entry `app.js`. */
export function routeFiles(app: string): string[] {
  const nodeOf = (route: string): string => found(new RegExp(`"${route}":\\[(\\d+)`).exec(app), `route ${route}`);
  return ["/", ROUTE].flatMap((route) => nodeFiles(app, nodeOf(route)));
}
export function firstPaintFonts(css: string): string[] {
  return [...css.matchAll(FIRST_PAINT_FONT)].map((match) => `/_app/immutable/assets/${match[2] ?? ""}`);
}
