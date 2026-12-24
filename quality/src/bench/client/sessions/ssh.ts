// S57: from the click on SSH of a device in a full list to the prompt of the device on the screen: the first terminal of the window, and one more after it.
import { onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import { STALL_MS, until } from "../watch.ts";
import { DRAWN_WATCH, untilDrawn } from "./drawn.ts";
import { DEVICES, ROWS, atList, withList } from "./list.ts";

/** `ann@example-host:~$ `, the prompt of the synthetic hub (`apps/client/browser/synthetic/tunnels.ts`). */
const PROMPT_CELLS = 20;
const CONNECT = 'button[aria-label="SSH to gpu-box"]';

async function openOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withList(desk, DRAWN_WATCH);
  const open = (): Promise<number> => untilDrawn(page, PROMPT_CELLS, "clicked", () => page.click(CONNECT));
  try {
    await atList(page, CONNECT);
    const first = await open();
    await page.click('[role="tablist"] button[aria-label^="Close"]');
    await until(page, "document.querySelector('.xterm') === null", STALL_MS);
    await atList(page, CONNECT);
    return { ssh_open: first, ssh_open_again: await open() };
  } finally {
    await context.close();
  }
}

export const s57SshOpen = onDesk((desk) => measured(desk, "s57", openOnce, {
  notes: [
    `${DEVICES} devices, ${ROWS} of them in the list; the prompt is there as soon as the socket is open, so the hub, the gateway and the device are not inside`,
    "the session and its socket pass through the harness, which costs some milliseconds",
  ],
}), openOnce);
