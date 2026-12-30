// S30: from the click on the tab Settings to its form, and from a key in the field Name to the next frame.
import type { Page } from "../engine.ts";
import type { Stack } from "../stack.ts";
import { clicks, heaviestPath, tab, walkCommand, type Walk } from "./steps.ts";

const NAME = "#device-panel-settings #device-name";

/** No element need change for a letter in a field, so the input event itself arms the watch for the next frame. */
const NEXT_FRAME = "document.addEventListener('input', () => window.__bench.armWhen(() => true), { capture: true, once: true })";

async function type(page: Page): Promise<void> {
  await page.evaluate(`void ${NEXT_FRAME}`);
  await page.keyboard.press("x");
}

const settingsWalk = (stack: Stack): Walk => ({
  metric: "s30-settings-tab",
  path: heaviestPath(stack),
  steps: [
    { name: "settings_tab", act: clicks(tab("settings")), from: "clicked", shown: `() => document.querySelector('${NAME}') !== null && document.querySelector('#device-delete-heading') !== null` },
    { name: "settings_key", before: clicks(NAME), act: type, from: "typed", shown: "() => false" },
  ],
  notes: ["the key is the first one of a visit; a text saves only when its field is left, so no request is inside"],
});

export const s30SettingsTab = walkCommand(18470, settingsWalk);
