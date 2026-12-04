import { applyTheme, storedTheme, storeTheme, THEMES } from '$lib/theme/theme';
import { applyMotion, storedMotion, storeMotion, MOTION_CHOICES } from '$lib/theme/motion-choice';
import { applyPalette, storedPalette, storePalette, PALETTES } from '$lib/palette/palette';
import { applyTypefaces, storedTypefaces, storeTypeface, TEXT_ROLES } from '$lib/typeface/typeface';
import { applyReader, storedReader, storeReader, CHAT_WIDTHS, FONT_SIZES } from '$lib/code/settings/reader';

export function localPreferences(): { appearance: Record<string, unknown>; code: Record<string, unknown> } {
  const faces = storedTypefaces(localStorage);
  return {
    appearance: { theme: storedTheme(localStorage), palette: storedPalette(localStorage), motion: storedMotion(localStorage), interfaceFont: faces.ui, monospaceFont: faces.mono },
    code: { ...storedReader(localStorage) },
  };
}

export function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

export function validatePreferences(appearance: Record<string, unknown>, code: Record<string, unknown>): void {
  const choices: Record<string, readonly unknown[]> = {
    theme: THEMES.map((v) => v.id), palette: PALETTES.map((v) => v.id), motion: MOTION_CHOICES.map((v) => v.id),
    interfaceFont: TEXT_ROLES[0].choices.map((v) => v.id), monospaceFont: TEXT_ROLES[1].choices.map((v) => v.id),
  };
  const reader: Record<string, readonly unknown[]> = { width: CHAT_WIDTHS.map((v) => v.id), contrast: [100, 150, 200], fontSize: FONT_SIZES };
  for (const [values, allowed] of [[appearance, choices], [code, reader]] as const) {
    for (const [key, value] of Object.entries(values)) {
      if (!allowed[key]?.includes(value)) throw new Error(`Invalid settings value: ${key}. Correct the file and reload it.`);
    }
  }
}

export function applyPreferences(appearance: Record<string, unknown>, code: Record<string, unknown>): void {
  validatePreferences(appearance, code);
  // An omitted field selects the default, as an empty settings file does.
  const memory = new Map<string, string>();
  const keys: Record<string, string> = { theme: 'anima.theme', palette: 'anima.palette', motion: 'anima.motion', interfaceFont: 'anima.typeface.ui', monospaceFont: 'anima.typeface.mono' };
  for (const [key, value] of Object.entries(appearance)) memory.set(keys[key] ?? key, String(value));
  for (const [key, value] of Object.entries(code)) memory.set(`anima.code.${key === 'fontSize' ? 'font-size' : key}`, String(value));
  const storage: Storage = { getItem: (key) => memory.get(key) ?? null, setItem: (key, value) => { memory.set(key, value); }, removeItem: (key) => { memory.delete(key); }, clear: () => { memory.clear(); }, key: (index) => [...memory.keys()][index] ?? null, length: memory.size };
  const theme = storedTheme(storage), palette = storedPalette(storage), motion = storedMotion(storage), faces = storedTypefaces(storage), reader = storedReader(storage);
  storeTheme(localStorage, theme); storePalette(localStorage, palette); storeMotion(localStorage, motion);
  storeTypeface(localStorage, 'ui', faces.ui); storeTypeface(localStorage, 'mono', faces.mono); storeReader(localStorage, reader);
  const root = document.documentElement;
  applyTheme(root, theme); applyPalette(root, palette); applyMotion(root, motion); applyTypefaces(root, faces); applyReader(root, reader);
}
