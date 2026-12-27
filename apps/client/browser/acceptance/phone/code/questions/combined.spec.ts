import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { questions } from '../question-hub';

test.use({
  hasTouch: true, signedIn: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

for (const mode of ['multiple', 'written'] as const) {
  test('DS-14: preserve ' + mode + ' answers across rotation and a smaller typing viewport', async ({ page, watch }, info) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await installDesktopShell(page.context(), EVERY_STATE);
    await installCodeAnswers(page.context());
    const state = await questions(page, true, mode);
    await page.goto('/code?thread=attention');
    const submit = page.getByRole('button', { name: 'Send answer' });
    const input = page.getByRole('textbox', { name: 'Write an answer' });
    await submit.tap();
    await expect(input).toBeFocused();
    await expect(input).toHaveAccessibleDescription(/Answer each question/);
    expect(state.sent).toHaveLength(0);
    const choices = page.getByRole('checkbox');
    await expect(choices).toHaveCount(mode === 'multiple' ? 2 : 0);
    if (mode === 'multiple') {
      await choices.first().tap();
      await choices.last().press('Space');
    }
    const note = 'Review both changes.\nKeep the signed version.';
    await input.fill(note);
    await page.setViewportSize({ width: 390, height: 390 });
    await input.press('End');
    await expect(input).toBeFocused();
    await expect.poll(() => input.evaluate(field => {
      const box = field.getBoundingClientRect();
      return [box.top + 2, box.bottom - 2].every(y => document.elementFromPoint(box.left + box.width / 2, y) === field);
    })).toBe(true);
    await expect(input).toBeInViewport({ ratio: 0.99 });
    await page.setViewportSize({ width: 600, height: 320 });
    await expect(input).toHaveValue(note);
    await input.press('Tab');
    await expect(submit).toBeFocused();
    await expect(submit).toBeInViewport({ ratio: 0.99 });
    await expect.poll(() => submit.evaluate(button => {
      const box = button.getBoundingClientRect();
      return button.contains(document.elementFromPoint(box.left + box.width / 2, box.bottom - 2));
    })).toBe(true);
    await page.screenshot({ path: info.outputPath('landscape.png') });
    await submit.press('Enter');
    await expect.poll(() => state.sent.length).toBe(1);
    const selected = mode === 'multiple' ? [{ kind: 'choice', id: '0' }, { kind: 'choice', id: '1' }] : [];
    expect(state.sent[0]?.answer).toEqual({
      kind: 'question', answers: [{ key: 'review', values: [...selected, { kind: 'free_text', text: note }] }],
    });
    expect(watch.pageErrors).toEqual([]);
  });
}

test('DS-14: identify each missing answer and preserve the completed fields on a phone', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 700 });
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  const state = await questions(page, false, 'grouped');
  await page.goto('/code?thread=attention');
  const submit = page.getByRole('button', { name: 'Send answer' });
  const version = page.getByRole('radio', { name: /Review the latest/ });
  const lint = page.getByRole('checkbox', { name: 'Lint' });
  const notes = page.getByRole('textbox', { name: 'Write an answer' });
  for (const [control, label] of [[version, 'Which version'], [lint, 'Which checks'], [notes, 'Any other instructions']] as const) {
    await submit.tap();
    await expect(control).toBeFocused();
    await expect(control).toHaveAttribute('aria-invalid', 'true');
    await expect(control).toHaveAccessibleDescription(new RegExp(label));
    const error = page.getByRole('group', { name: new RegExp(label) }).getByRole('status');
    await expect(control).toBeInViewport({ ratio: 0.99 });
    await expect(error).toBeInViewport({ ratio: 0.99 });
    expect(state.sent).toHaveLength(0);
    if (control === notes) await notes.fill('Keep changes local.');
    else {
      if (control === lint) await page.screenshot({ path: info.outputPath('validation.png') });
      await control.press('Space');
      await expect(control).toBeChecked();
    }
    await expect(error).toHaveCount(0);
    await expect(control).toHaveAccessibleDescription('');
  }
  await submit.tap();
  await expect.poll(() => state.sent.length).toBe(1);
  expect(state.sent[0]?.answer).toEqual({ kind: 'question', answers: [
    { key: 'review', values: [{ kind: 'choice', id: '0' }] },
    { key: 'checks', values: [{ kind: 'choice', id: 'lint' }] },
    { key: 'notes', values: [{ kind: 'free_text', text: 'Keep changes local.' }] },
  ] });
  expect(watch.pageErrors).toEqual([]);
});
