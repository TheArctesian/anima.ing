// Offscreen WebKit only. DOM events are deliberately synthetic, never keyboard or pointer proof.
import { tick } from 'svelte';
import { preferences } from '$lib/vpn/runtime/preferences';
import { node, origin, trace } from './synthetic';

function requireState(ok: unknown, message: string) {
  if (!ok) throw new Error(message);
}

async function press(name: string) {
  const button = [...document.querySelectorAll('button')].find(row => row.textContent.trim() === name);
  if (!button) throw new Error('Missing button ' + name);
  button.click();
  await tick();
  return button;
}

function select(label: string) {
  const field = document.querySelector<HTMLSelectElement>('select[aria-label="' + label + '"]');
  if (!field) throw new Error('Missing field ' + label);
  return field;
}

const quick = 'Quick Connect preference';
const measure = 'Measure and select fastest';

async function persist(label: string, value: string) {
  const field = select(label);
  field.value = value;
  field.dispatchEvent(new Event('change', { bubbles: true }));
  await tick();
  await press('Nodes');
  await press('Profiles');
  requireState(select(label).value === value, 'Selection lost after reopening ' + label);
}

async function city() {
  await persist('City for Workshop', 'ams');
  await press('Nodes');
  const input = document.querySelector<HTMLInputElement>('input[type=search]');
  if (!input) throw new Error('Node search missing');
  for (const query of ['Paris', 'Amsterdam']) {
    input.value = query;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    await tick();
    requireState(document.body.textContent.includes(query === 'Paris' ? 'No matching nodes.' : 'Workshop'), query);
  }
  await press('Profiles');
}

async function trust(checked: boolean) {
  const backup = () => document.querySelector<HTMLInputElement>('input[aria-label="Trust Workshop as a backup"]');
  backup()?.click();
  await tick();
  await press('Nodes');
  await press('Profiles');
  requireState(backup()?.checked === checked, 'Unexpected backup preference');
}

function message(variant: string, busy: boolean) {
  if (variant === 'missing-key') return 'Connect this computer to Link first.';
  if (variant === 'unavailable') return 'No measurements available.';
  return busy ? 'Measuring Workshop' : 'Workshop · 17 ms';
}

async function probe(variant: string, phase: string) {
  if (variant === 'paused' && phase === 'after') await press('Release sample');
  else {
    const button = await press(measure);
    if (variant === 'locked') {
      requireState(button.getAttribute('aria-disabled') === 'true' && !trace.length, 'Locked action accepted');
      return;
    }
    if (variant === 'paused') {
      requireState(button.getAttribute('aria-busy') === 'true', 'Missing busy indicator');
      button.click();
      await tick();
    }
  }
  const busy = variant === 'paused' && phase !== 'after';
  const expected = message(variant, busy);
  for (let i = 0; i < 20 && document.querySelector('[role=status]')?.textContent !== expected; i++) await tick();
  requireState(document.querySelector('[role=status]')?.textContent === expected, expected);
  requireState(trace.join() === (variant === 'missing-key' ? 'status' : 'status,offer,measure'), 'Unexpected probe count');
  const chosen = expected.endsWith('17 ms') ? 'fastest' : node.fingerprint;
  requireState(preferences(origin).quick === chosen, 'Wrong saved preference');
  if (!busy) requireState(!document.querySelector('button[aria-busy=true]'), 'Still busy');
}

export async function selfTest(task: string, phase: string) {
  if (phase === 'before') {
    await press('Profiles');
    const value = select(quick).selectedOptions[0].label;
    if (task === 'offline') requireState(value === 'Saved node offline', 'Missing offline fallback');
  } else if (task === 'offline') await persist(quick, node.fingerprint);
  else if (task === 'type') await persist('Node type for Workshop', phase === 'after' ? '' : 'Local server');
  else if (task === 'city') await city();
  else if (task === 'backup') await trust(phase !== 'after');
  else await probe(task, phase);
  await document.fonts.ready;
  requireState(!trace.includes('blocked'), 'Unexpected transport request');
  return {
    task, phase, viewport: [innerWidth, innerHeight], agent: navigator.userAgent,
    trace: [...trace], saved: preferences(origin), text: document.body.innerText,
  };
}
