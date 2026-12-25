import { mount } from 'svelte';
import { applyMotion, storedMotion } from '$lib/theme/motion-choice';
import { applyPalette, storedPalette } from '$lib/palette/palette';
import { applyTheme, storedTheme } from '$lib/theme/theme';
import '../styles/tokens.css';
import './fonts.css';
import './bar.css';
import Bar from './Bar.svelte';

/*
 * The bar of voice control (VOC-046): a window of its own, with no session, no hub and no commands of the shell. The shell
 * gives it one line at a time (`apps/desktop/src-tauri/src/voice/bar.rs`).
 */
const root = document.documentElement;
applyTheme(root, storedTheme(localStorage));
applyPalette(root, storedPalette(localStorage));
applyMotion(root, storedMotion(localStorage));

const bar = mount(Bar, { target: document.body });
Reflect.set(window, 'show', bar.show);
