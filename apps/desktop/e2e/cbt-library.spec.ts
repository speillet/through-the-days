// Fictional journals only; the shared fixture fails any attempted remote request.
import { readFileSync } from 'node:fs';
import type { CbtSnapshot } from '../src/api/cbt-preview';
import type { GuidedTemplate } from '../src/api/guided-types';
import { MEMORY_STORAGE_KEY } from '../src/api/memory-key';
import { entry, expect, expectNoHorizontalOverflow, expectNoSeriousViolations, openView, seedJournal, tabTo, test } from './fixtures';

const templates = JSON.parse(readFileSync(new URL('../../../crates/journal-core/assets/cbt-templates.json', import.meta.url), 'utf8')).templates as GuidedTemplate[];
const DATE = '2026-11-22';
// Deliberate multilingual synthetic authored text.
const ANSWER = 'Une observation fictive, avec une nuance 日本語 🌿';

for (const template of templates) {
  test(`previews, skips and resumes ${template.id} offline with its original answers`, async ({ page, context }) => {
    await seedJournal(page, { active: [entry(DATE, 'morning', 'Fictional independent journal writing.')], preferences: { gentle: template.exercise === 'positiveEvidence' } });
    await openView(page, 'CBT & ACT Exercises');
    await page.getByRole('button', { name: 'Exercise library', exact: true }).click();
    await page.getByRole('button', { name: `Preview ${template.title}`, exact: true }).click();
    const preview = page.getByRole('region', { name: 'Offline exercise library' });
    for (const step of template.steps) await expect(preview.getByText(step.question, { exact: true })).toBeVisible();
    const before = await page.evaluate(key => JSON.parse(localStorage.getItem(key)!).journal as CbtSnapshot, MEMORY_STORAGE_KEY);
    expect(before.guidedExercises ?? []).toEqual([]);
    expect(before.cbtPlans ?? []).toEqual([]);
    await context.setOffline(true);
    await page.getByRole('button', { name: 'Start CBT reflection', exact: true }).click();
    const reflection = page.getByRole('region', { name: 'CBT reflection', exact: true });
    await reflection.getByRole('textbox', { name: 'Your CBT answer' }).fill(ANSWER);
    await reflection.getByRole('button', { name: 'Pause', exact: true }).click();
    await expect(page.getByRole('button', { name: 'Resume CBT reflection' })).toBeVisible();
    await context.setOffline(false);
    await page.reload();
    await openView(page, 'CBT & ACT Exercises');
    await page.getByRole('button', { name: 'Exercise library', exact: true }).click();
    await context.setOffline(true);
    await page.getByRole('button', { name: 'Resume CBT reflection', exact: true }).click();
    await expect(reflection.getByRole('textbox', { name: 'Your CBT answer' })).toHaveValue(ANSWER);
    for (let at = 1; at < template.steps.length; at++) {
      await reflection.getByRole('button', { name: 'Skip', exact: true }).click();
      await expect(reflection.getByRole('heading', { name: template.steps[at].question, exact: true })).toBeFocused();
      await expect(reflection.getByRole('textbox', { name: 'Your CBT answer' })).toHaveValue('');
    }
    await reflection.getByRole('button', { name: 'Complete reflection', exact: true }).click();
    const saved = await page.evaluate(key => JSON.parse(localStorage.getItem(key)!).journal as CbtSnapshot, MEMORY_STORAGE_KEY);
    expect(saved.guidedExercises).toHaveLength(1);
    expect(saved.guidedExercises![0].record).toMatchObject({ templateId: template.id, status: 'completed', answers: { [template.steps[0].key]: ANSWER } });
    expect(saved.cbtPlans ?? []).toEqual([]);
    expect(saved.cbtPractices ?? []).toEqual([]);
    await expect(page.getByRole('button', { name: 'Open ACT reflection' })).toHaveCount(0);
  });
}

test('offers canonical ACT values and an ordinary experiment plan through keyboard-accessible previews', async ({ page }) => {
  await seedJournal(page, { active: [] });
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Exercise library', exact: true }).click();
  const preview = page.getByRole('button', { name: 'Preview Values-to-action reflection', exact: true });
  await tabTo(page, preview);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { name: 'What matters, one small step', exact: true })).toBeVisible();
  await expectNoSeriousViolations(page, 'extended exercise library');
  await expectNoHorizontalOverflow(page, 'extended exercise library');
  await page.getByRole('button', { name: 'Start ACT reflection', exact: true }).click();
  await expect(page.getByRole('region', { name: 'ACT reflection', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await page.getByRole('button', { name: 'Exercise library', exact: true }).click();
  await page.getByRole('button', { name: 'Preview Behavioural experiment', exact: true }).click();
  await page.getByRole('button', { name: 'Start behavioural experiment', exact: true }).click();
  await page.getByRole('textbox', { name: 'What do you predict might happen?' }).fill('A fictional, uncertain prediction.');
  await page.getByRole('button', { name: 'Save and return to exercises', exact: true }).click();
  const saved = await page.evaluate(key => JSON.parse(localStorage.getItem(key)!).journal as CbtSnapshot, MEMORY_STORAGE_KEY);
  expect(saved.guidedExercises!.map(item => item.record.templateId)).toEqual(['act.values-action.v1']);
  expect(saved.cbtPlans).toHaveLength(1);
  expect(saved.cbtPlans![0].record).toMatchObject({ kind: 'activation', prediction: 'A fictional, uncertain prediction.', outcome: null });
});
