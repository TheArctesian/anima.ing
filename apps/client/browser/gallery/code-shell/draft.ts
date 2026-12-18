import { expect, type Locator, type Page } from '@playwright/test';
import { HEIGHT } from '../shots';

export const card = (inbox: Locator, title: string): Locator => inbox.getByRole('button', { name: new RegExp(title) }).first();

/** A pointer on a thread row aims at the start of its title: on hover the row's actions cover the middle of the row. */
export const ON_TITLE = { position: { x: 24, y: 12 } } as const;

/** A new thread from an open thread of `/Users/you/anima`: the draft keeps one heading and names the project in its picker (TH229). */
export async function newThread(page: Page, inbox: Locator, picking: boolean): Promise<readonly Locator[]> {
  await card(inbox, 'Review the sign-in flow').click(ON_TITLE);
  await inbox.getByRole('button', { name: 'New thread' }).click();
  await page.mouse.move(1000, HEIGHT / 2);
  await expect(page.getByRole('heading', { name: 'What should we work on?' })).toBeVisible();
  const project = page.getByRole('group', { name: 'Project and computer' }).getByRole('button', { name: 'anima', exact: true });
  await expect(project).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  if (picking) {
    await project.click();
    await expect(page.getByRole('listbox', { name: 'Projects' })).toBeVisible();
  }
  return [];
}

export async function openModels(page: Page, inbox: Locator, program: string | null, listed = true): Promise<readonly Locator[]> {
  await newThread(page, inbox, false);
  await page.getByRole('button', { name: /^Claude Code default/ }).click();
  const picker = page.getByRole('dialog', { name: 'Model' });
  await expect(listed ? picker.getByText('Opus 4.7') : picker.getByRole('button', { name: 'Retry' })).toBeVisible();
  if (program !== null) await picker.getByRole('button', { name: program, exact: true }).click();
  await page.mouse.move(1000, HEIGHT - 20);
  return [picker];
}


export async function addProject(page: Page, inbox: Locator, browse: boolean): Promise<readonly Locator[]> {
  await newThread(page, inbox, true);
  await page.getByRole('option', { name: 'Add project' }).click();
  const palette = page.getByRole('dialog', { name: 'Add project' });
  await expect(palette.getByText('Sources')).toBeVisible();
  if (browse) {
    await palette.getByRole('option', { name: /Local folder/ }).click();
    await expect(palette.getByRole('option', { name: 'spikes' })).toBeVisible();
  }
  await page.mouse.move(1000, HEIGHT - 20);
  return [palette];
}
