// S77: the page Settings from a full page Devices: from the click to the Account panel, and from the click on each section to its panel.
import { DEVICE_ROW, linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";
import { fromDevices, onHub, openSettings, showSection } from "./visit.ts";

/** Machine updates loads when it shows, from every daemon of the fleet; the panels of the others were mounted with the page. */
const UPDATES = "settings-machine-updates";
/** The newest release of the seed `updates`. */
const RELEASE = "0.8.26";
const MOUNTED = ["settings-notifications", "settings-check-defaults", "settings-retention", "settings-appearance", "settings-integrations", "settings-api-keys", "settings-vpn"];

/** Needs `--seed channels,updates`: the fleet has no channel and no rollout. */
export const s77SettingsOpen = onHub("s77", 18487, (browser, stack) => fromDevices(browser, stack, async ({ page, open, counts }) => {
  const sections: number[] = [];
  for (const id of MOUNTED) sections.push(await showSection(page, id));
  const updates = await showSection(page, UPDATES);
  if (!(await page.evaluate<boolean>(`document.querySelector('[data-section="${UPDATES}"]').textContent.includes('${RELEASE}')`))) throw new Error("bench: the machine updates show no release of the seed");
  await page.click(linkSelector("/devices"));
  await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
  await page.waitForLoadState("networkidle");
  return { waits: { settings_open: open, settings_again: await openSettings(page), settings_section: sections, settings_updates: updates }, counts };
}), {
  notes: ["settings_open also loads the scripts of the page, settings_again has them", `settings_section is the click on each of ${MOUNTED.join(", ")}, once the page was idle; the counts are those of the opening until the network was idle, without the bytes of the bodies`],
  stop: "the first task after the frame with the panel and its data",
});
