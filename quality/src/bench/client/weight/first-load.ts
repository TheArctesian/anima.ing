// S87: the files of the build that a browser with an empty cache asks for until Devices is on the screen, and the bytes that the hub sends for each. A count.
import { existsSync, readFileSync } from "node:fs";
import { extname, join } from "node:path";
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, freshVisit, startStack, stopStack, write, type ClientOptions, type Stack } from "../stack.ts";
import { STALL_MS, sampled, until } from "../watch.ts";

/** What a page loads after its first content without a person: its fonts and the parts that it imports later. */
const LATER_MS = 3000;
const PAGE = "/index.html";
const KINDS: Record<string, string> = { ".js": "scripts", ".css": "styles", ".woff2": "fonts", ".woff": "fonts", ".otf": "fonts", ".ttf": "fonts" };
/** What a browser says that it can read. */
const ACCEPTS = "gzip, deflate, br, zstd";

/** The paths of the page and of the files of the build that it asks for. */
async function asked(options: ClientOptions, stack: Stack): Promise<string[]> {
  const browser = await launch(options.tree, options.browser);
  try {
    const { page, traffic } = await freshVisit(browser, stack.signed);
    await page.goto(`${stack.signed.origin}/`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await Bun.sleep(LATER_MS);
    await traffic.settle();
    return [...new Set(traffic.exchanges.map((one) => (one.url === "/" ? PAGE : decodeURIComponent(one.url))))];
  } finally {
    await browser.close();
  }
}

export const s87FirstLoad: Command = async (root, args) => {
  const options = clientOptions(root, args, 18497);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const build = join(options.tree, "apps", "client", "build");
  try {
    const { all: [paths = []], stalls } = await sampled(1, () => asked(options, stack));
    const files = paths.filter((path) => existsSync(join(build, path)));
    const sizes: Record<string, number> = { sent: 0, gzip: 0 };
    let compressed = 0;
    for (const path of files) {
      const answer = await fetch(`${stack.signed.origin}${path === PAGE ? "/" : path}`, { headers: { "accept-encoding": ACCEPTS }, decompress: false });
      if (!answer.ok) throw new Error(`bench: ${path} was answered ${answer.status}`);
      const sent = (await answer.arrayBuffer()).byteLength;
      const kind = KINDS[extname(path)] ?? "other";
      sizes["sent"] = (sizes["sent"] ?? 0) + sent;
      sizes[`sent_${kind}`] = (sizes[`sent_${kind}`] ?? 0) + sent;
      sizes["gzip"] = (sizes["gzip"] ?? 0) + Math.min(sent, Bun.gzipSync(readFileSync(join(build, path))).length);
      if (answer.headers.has("content-encoding")) compressed++;
    }
    const counts = { ...sizes, files: files.length, files_sent_compressed: compressed, stalls };
    write(options, {
      metric: "s87-first-load", unit: "bytes", samples: [sizes["sent"] ?? 0], counts,
      clock: { start: "the navigation to / with an empty cache", stop: `${LATER_MS / 1000} s after the first device and an idle network`, where: `${options.browser} headless names the files; the harness asks the hub for each again and counts the bytes of the body` },
      notes: ["gzip is what the same files would take with gzip, each by itself", `files: ${files.join(" ")}`],
    });
    console.log(`METRIC first_load ${((sizes["sent"] ?? 0) / 1e6).toFixed(3)} MB`);
    for (const [name, bytes] of Object.entries(sizes)) console.log(`METRIC first_load.${name} ${(bytes / 1e6).toFixed(3)} MB`);
    console.log(`METRIC first_load.files ${files.length} count\nMETRIC first_load.files_sent_compressed ${compressed} count`);
    return 0;
  } finally {
    await stopStack(stack);
  }
};
