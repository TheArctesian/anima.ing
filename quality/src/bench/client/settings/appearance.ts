// S78: the theme, the colours and the typeface in Settings: from the click to the page drawn with the new choice.
import { clicked } from "../code/desk.ts";
import { STALL_MS } from "../watch.ts";
import { fromDevices, onHub, showSection } from "./visit.ts";

/** A loaded font is no change of the document that the watch could see: an attribute then changes with it. WebKit sends no `loadingdone` for it. */
const WATCH_FONTS = `(() => {
  let before = 0;
  const look = () => {
    const loaded = [...document.fonts].filter((face) => face.status === 'loaded').length;
    if (loaded !== before) document.documentElement.setAttribute('data-bench-fonts', String(loaded));
    before = loaded;
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
})();`;
/** Longer than the cross-fade of a theme, so that the next choice does not meet it. */
const FADED_MS = 1000;

interface Choice {
  name: string;
  group: string;
  value: string;
  /** The attribute of the document that holds the choice. */
  mark: string;
  /** The family that the choice loads. */
  font?: string;
}

const CHOICES: Choice[] = [
  { name: "theme_light", group: "Theme", value: "light", mark: "data-theme" },
  { name: "theme_dark", group: "Theme", value: "dark", mark: "data-theme" },
  { name: "palette", group: "Colours", value: "nord", mark: "data-palette" },
  { name: "typeface", group: "Interface font", value: "opendyslexic", mark: "data-font-ui", font: "OpenDyslexic Nerd Font Propo" },
  { name: "typeface_back", group: "Interface font", value: "ibm-plex-sans", mark: "data-font-ui" },
];

const drawn = ({ value, mark, font }: Choice): string => {
  const loaded = font === undefined ? "true" : `[...document.fonts].some((face) => face.family.includes('${font}') && face.status === 'loaded')`;
  return `() => document.documentElement.getAttribute('${mark}') === '${value}' && ${loaded}`;
};

export const s78Appearance = onHub("s78", 18488, (browser, stack) => fromDevices(browser, stack, async ({ page, counts }) => {
  await showSection(page, "settings-appearance");
  const waits: Record<string, number> = {};
  for (const choice of CHOICES) {
    waits[choice.name] = await clicked(page, `[role="radiogroup"][aria-label="${choice.group}"] [data-value="${choice.value}"]`, drawn(choice), { timeout: STALL_MS });
    await Bun.sleep(FADED_MS);
  }
  return { waits, counts };
}, WATCH_FONTS), {
  notes: ["the choices are only in Settings, so the page drawn again is Settings and not Devices", "typeface loads its fonts from the hub on loopback, the first time in each visit; the fade of a theme that follows the first frame is not inside"],
  stop: "the first task after the frame with the choice, for a typeface once its font is loaded",
});
