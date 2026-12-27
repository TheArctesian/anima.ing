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
    await input.scrollIntoViewIfNeeded();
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
