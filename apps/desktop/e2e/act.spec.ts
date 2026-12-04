// Compiled ACT journeys use fictional journals and a deterministic transport.
// The shared fixture blocks remote requests; no key or model is involved.
import { readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import type { CbtSnapshot } from '../src/api/cbt-preview';
import type { GuidedTemplate } from '../src/api/guided-types';
import { MEMORY_STORAGE_KEY } from '../src/api/memory-key';
import { entry, expect, expectNoHorizontalOverflow, expectNoSeriousViolations, openView, seedJournal, tabTo, test } from './fixtures';

const TODAY = '2026-11-22';
const registry = JSON.parse(readFileSync(new URL('../../../crates/journal-core/assets/act-templates.json', import.meta.url), 'utf8')) as {
  framing: string; templates: GuidedTemplate[];
};
// Deliberate multilingual fixture preserves independently authored French text.
const ANSWER = 'Fixture fictive : je remarque cette pensée sans devoir la résoudre 🌿';
// Deliberate multilingual fixture is a chosen direction, never an inferred value.
const VALUE = 'Fixture fictive : être présente avec mes proches, à mon rythme.';
// Deliberate multilingual fixture is selected journal text, sent without translation.
const WRITING = 'Fixture fictive : une pensée revient quand je regarde le brouillon.';
const UNSELECTED = 'An unselected fictional difficulty stays outside the request.';
const STEP = 'Send one fictional friend a short message.';

function exercises(page: Page) {
  return page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'CBT & ACT Exercises', exact: true });
}
function reflection(page: Page) { return page.getByRole('region', { name: 'ACT reflection', exact: true }); }
function answer(page: Page) { return reflection(page).getByRole('textbox', { name: 'Your ACT answer', exact: true }); }
async function snapshot(page: Page): Promise<CbtSnapshot> {
  return page.evaluate((key) => JSON.parse(window.localStorage.getItem(key) ?? '{}').journal, MEMORY_STORAGE_KEY);
}
async function noCreatedRecords(page: Page) {
  const saved = await snapshot(page);
  expect(saved.guidedExercises ?? []).toEqual([]);
  expect(saved.cbtPractices ?? []).toEqual([]);
  expect(saved.cbtPlans ?? []).toEqual([]);
}
async function manual(page: Page, title: string) {
  await exercises(page).click();
  await page.getByRole('button', { name: 'New ACT reflection', exact: true }).click();
  await page.getByRole('button', { name: `Preview ${title}`, exact: true }).click();
  await page.getByRole('button', { name: 'Start ACT reflection', exact: true }).click();
  await expect(reflection(page)).toBeVisible();
}
async function stage(page: Page, label: string) {
  await reflection(page).getByRole('navigation', { name: 'ACT reflection stages' }).getByRole('button', { name: label, exact: true }).click();
}
async function selectedJournal(page: Page, route: 'entry' | 'catalogue' = 'catalogue') {
  await seedJournal(page, { active: [
    entry(TODAY, 'morning', WRITING, { reflection: { intention: '', proudOf: '', difficulty: UNSELECTED, nextStep: '', helped: '', learned: '' } }),
    entry('2026-11-21', 'evening', 'A fictional draft was put aside yesterday.'),
  ] });
  await page.goto('/e2e/practice-harness.html');
  if (route === 'entry') await page.getByRole('button', { name: 'Explore with CBT or ACT', exact: true }).click();
  else {
    await exercises(page).click();
    await page.getByRole('button', { name: 'Analyse journal for CBT or ACT', exact: true }).click();
  }
  await expect(page.getByRole('heading', { name: 'Start from your journal', exact: true })).toBeVisible();
  await expect(page.getByRole('combobox', { name: 'Requested approach', exact: true })).toHaveValue('cbt');
  await page.getByRole('checkbox', { name: `${TODAY} · Morning · Writing`, exact: true }).check();
}
async function approveAct(page: Page) {
  await selectedJournal(page);
  await page.getByRole('combobox', { name: 'Requested approach', exact: true }).selectOption('act');
  await page.getByRole('button', { name: 'Preview journal analysis', exact: true }).click();
  await page.getByRole('button', { name: 'Send selected journal text', exact: true }).click();
  await page.getByRole('button', { name: 'Choose this hypothesis', exact: true }).click();
  await page.getByRole('textbox', { name: 'My reflection target', exact: true }).fill('My own fictional direction for this practice.');
  await page.getByRole('combobox', { name: 'Chosen exercise', exact: true }).selectOption('actValuesAction');
  await page.getByRole('button', { name: 'Save practice path', exact: true }).click();
  await expect(reflection(page).getByRole('heading', { name: 'What matters, one small step', exact: true })).toBeVisible();
}

for (const template of registry.templates) {
  test(`previews every question and resumes ${template.id} offline without inferred answers`, async ({ page, context }) => {
    const journal = entry(TODAY, 'morning', 'Fictional journal prose remains independent of ACT answers.');
    await seedJournal(page, { active: [journal] });
    await exercises(page).click();
    await page.getByRole('button', { name: 'New ACT reflection', exact: true }).click();
    await page.getByRole('button', { name: `Preview ${template.title}`, exact: true }).click();
    const preview = page.locator('.act-preview');
    for (const step of template.steps) await expect(preview.getByText(step.question, { exact: true })).toBeVisible();
    await noCreatedRecords(page);
    await context.setOffline(true);
    await page.getByRole('button', { name: 'Start ACT reflection', exact: true }).click();
    await expect(answer(page)).toHaveValue('');
    await answer(page).fill(ANSWER);
    await reflection(page).getByRole('button', { name: 'Next', exact: true }).click();
    await expect(reflection(page).getByRole('heading', { name: template.steps[1].question, exact: true })).toBeFocused();
    await expect(answer(page)).toHaveValue('');
    await reflection(page).getByRole('button', { name: 'Pause', exact: true }).click();
    await expect(page.getByRole('button', { name: 'Resume ACT reflection', exact: true })).toHaveCount(1);
    const before = (await snapshot(page)).guidedExercises![0].record;
    await context.setOffline(false);
    await page.reload();
    await exercises(page).click();
    await page.getByRole('button', { name: 'ACT reflections', exact: true }).click();
    await context.setOffline(true);
    await page.getByRole('button', { name: 'Resume ACT reflection', exact: true }).click();
    await expect(answer(page)).toHaveValue('');
    await reflection(page).getByRole('button', { name: 'Previous', exact: true }).click();
    await expect(answer(page)).toHaveValue(ANSWER);
    for (let index = 1; index < template.steps.length; index += 1) {
      await reflection(page).getByRole('button', { name: 'Skip', exact: true }).click();
      await expect(reflection(page).getByRole('heading', { name: template.steps[index].question, exact: true })).toBeFocused();
      await expect(answer(page)).toHaveValue('');
    }
    await reflection(page).getByRole('button', { name: 'Complete reflection', exact: true }).click();
    const saved = await snapshot(page);
    expect(saved.guidedExercises).toHaveLength(1);
    expect(saved.guidedExercises![0].record).toEqual(expect.objectContaining({ id: before.id, templateId: template.id, status: 'completed', answers: { ...before.answers } }));
    expect(saved.cbtPlans ?? []).toEqual([]);
    expect(saved.cbtPractices ?? []).toEqual([]);
    await page.getByRole('button', { name: 'Open ACT reflection', exact: true }).click();
    await reflection(page).getByRole('button', { name: 'Return to Journal', exact: true }).click();
    await expect(page.getByRole('region', { name: 'Morning journal', exact: true })).toContainText('Fictional journal prose remains independent');
  });
}

for (const route of ['entry', 'catalogue'] as const) {
  test(`requires a fresh exact ACT approach preview from the ${route} route without automatically sending`, async ({ page }) => {
    await selectedJournal(page, route);
    await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '0');
    await page.getByRole('combobox', { name: 'Requested approach', exact: true }).selectOption('act');
    await page.getByRole('checkbox', { name: '2026-11-21 · Evening · Writing', exact: true }).check();
    await page.getByRole('button', { name: 'Preview journal analysis', exact: true }).click();
    await expect(page.getByText('ACT · OpenAI · synthetic-journal-model', { exact: true })).toBeVisible();
    await expect(page.locator('.cbt-consent-sources').getByText(WRITING, { exact: true })).toBeVisible();
    await expect(page.locator('.cbt-consent-sources')).not.toContainText(UNSELECTED);
    await page.getByRole('combobox', { name: 'Requested approach', exact: true }).selectOption('both');
    await expect(page.getByRole('button', { name: 'Send selected journal text', exact: true })).toHaveCount(0);
    await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '0');
    await page.getByRole('button', { name: 'Preview journal analysis', exact: true }).click();
    await expect(page.getByText('CBT and ACT · OpenAI · synthetic-journal-model', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Cancel send preview', exact: true }).click();
    await noCreatedRecords(page);
    await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '0');
  });
}

test('offers at most two exercises across Both and creates nothing when the result is declined', async ({ page }) => {
  await selectedJournal(page);
  await page.getByRole('combobox', { name: 'Requested approach', exact: true }).selectOption('both');
  await page.getByRole('button', { name: 'Preview journal analysis', exact: true }).click();
  await page.getByRole('button', { name: 'Send selected journal text', exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '1');
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-approach', 'both');
  const hypothesis = page.locator('.cbt-hypothesis');
  await expect(hypothesis.locator('p > strong')).toHaveText(['CBT · Thought record', 'ACT · What matters, one small step']);
  await noCreatedRecords(page);
  await page.getByRole('button', { name: 'Discard analysis', exact: true }).click();
  await noCreatedRecords(page);
});

test('accepts a journal-led ACT path and preserves separate later attempts without another request', async ({ page, context }) => {
  await approveAct(page);
  await expect(answer(page)).toHaveValue('');
  await stage(page, 'Your direction');
  await expect(answer(page)).toHaveValue('');
  await answer(page).fill(VALUE);
  await reflection(page).getByRole('button', { name: 'Pause', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Practice path', exact: true })).toBeVisible();
  await page.getByRole('textbox', { name: 'My review notes', exact: true }).fill('An independently authored fictional practice note.');
  await page.getByRole('button', { name: 'Save now', exact: true }).click();
  await page.getByLabel('Attempt date', { exact: true }).fill('2026-11-23');
  await page.getByRole('combobox', { name: 'Exercise for this attempt', exact: true }).selectOption('actPresentMoment');
  await page.getByRole('button', { name: 'Start another attempt', exact: true }).click();
  await expect(reflection(page).getByRole('heading', { name: 'Notice this moment', exact: true })).toBeVisible();
  await expect(answer(page)).toHaveValue('');
  await answer(page).fill('A fictional blue cup on the table.');
  await reflection(page).getByRole('button', { name: 'Pause', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Open saved attempt', exact: true })).toHaveCount(2);
  await expect(page.getByText('ACT reflection · 2026-11-23 · Paused', { exact: true })).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '1');
  const saved = await snapshot(page);
  expect(saved.guidedExercises).toHaveLength(2);
  expect(saved.guidedExercises!.map(({ record }) => record.templateId).sort()).toEqual(['act.present-moment.v1', 'act.values-action.v1']);
  expect(saved.guidedExercises!.find(({ record }) => record.templateId === 'act.values-action.v1')!.record.answers.value).toBe(VALUE);
  expect(saved.cbtPlans ?? []).toEqual([]);
  await page.reload();
  await exercises(page).click();
  await context.setOffline(true);
  await page.getByRole('button', { name: 'Practice paths', exact: true }).click();
  await page.getByRole('button', { name: 'Open practice path', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'My review notes', exact: true })).toHaveValue('An independently authored fictional practice note.');
  await page.getByRole('button', { name: 'Open saved attempt', exact: true }).first().click();
  await stage(page, 'Your direction');
  await expect(answer(page)).toHaveValue(VALUE);
});

test('creates an ACT-origin action only after editable explicit confirmation', async ({ page }) => {
  await seedJournal(page, {});
  await manual(page, 'What matters, one small step');
  await stage(page, 'Your direction');
  await answer(page).fill(VALUE);
  await stage(page, 'A small action');
  await answer(page).fill(STEP);
  await stage(page, 'Returning to this');
  await reflection(page).getByRole('button', { name: 'Complete reflection', exact: true }).click();
  expect((await snapshot(page)).cbtPlans ?? []).toEqual([]);
  await page.getByRole('button', { name: 'Open ACT reflection', exact: true }).click();
  await reflection(page).getByRole('button', { name: 'Plan a small action', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Action to plan', exact: true })).toHaveValue(STEP);
  await page.getByRole('button', { name: 'Cancel action plan', exact: true }).click();
  expect((await snapshot(page)).cbtPlans ?? []).toEqual([]);
  await reflection(page).getByRole('button', { name: 'Plan a small action', exact: true }).click();
  await page.getByRole('textbox', { name: 'Action to plan', exact: true }).fill('Write a shorter fictional message instead.');
  await page.getByRole('button', { name: 'Create action plan', exact: true }).click();
  await expect(page.getByLabel('What small step would you like to try?', { exact: true })).toHaveValue('Write a shorter fictional message instead.');
  await expect(page.getByRole('combobox', { name: 'What happened?', exact: true })).toHaveValue('');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('notYet');
  await page.getByRole('button', { name: 'Save and return to exercises', exact: true }).click();
  const saved = await snapshot(page);
  expect(saved.cbtPlans).toHaveLength(1);
  expect(saved.cbtPlans![0].record).toEqual(expect.objectContaining({ guidedExerciseId: saved.guidedExercises![0].record.id, outcome: 'notYet' }));
  expect(saved.guidedExercises![0].record.answers.value).toBe(VALUE);
  expect(saved.guidedExercises![0].record.status).toBe('completed');
});

test('projects the authored ACT value once and follows exact source permissions through reading views', async ({ page }) => {
  await seedJournal(page, {});
  await manual(page, 'What matters, one small step');
  await answer(page).fill('A fictional context that must not replace the chosen value excerpt.');
  await stage(page, 'Your direction');
  await answer(page).fill(VALUE);
  await stage(page, 'Returning to this');
  await reflection(page).getByRole('button', { name: 'Complete reflection', exact: true }).click();
  await openView(page, 'Weekly Review');
  const weekly = page.getByRole('region', { name: 'CBT and ACT reflection', exact: true });
  await expect(weekly).toContainText('1 exercise started, 1 completed');
  const source = weekly.getByRole('article', { name: 'ACT reflection source', exact: true });
  await expect(source).toHaveCount(1);
  await expect(source).toContainText('ACT · What matters, one small step');
  await expect(source).toContainText(VALUE);
  await expect(source).not.toContainText('A fictional context that must not replace');
  await page.getByRole('textbox', { name: /^Your notes/ }).fill('Fictional weekly notes remain independent of ACT inclusion.');
  await openView(page, 'The Path So Far');
  const layer = page.getByRole('checkbox', { name: 'CBT and ACT exercises and action plans', exact: true });
  await expect(layer).not.toBeChecked();
  await expect(page.getByRole('article', { name: 'ACT reflection source', exact: true })).toHaveCount(0);
  await layer.check();
  await page.getByRole('article', { name: 'ACT reflection source', exact: true }).getByRole('button', { name: 'Open ACT reflection', exact: true }).click();
  await stage(page, 'Your direction');
  await expect(answer(page)).toHaveValue(VALUE);
  const include = reflection(page).getByRole('switch', { name: 'Include this ACT reflection in insights', exact: true });
  await include.focus();
  await page.keyboard.press('Space');
  await expect(include).not.toBeChecked();
  await reflection(page).getByRole('button', { name: 'Back to exercises', exact: true }).click();
  await openView(page, 'The Path So Far');
  await expect(layer).toBeChecked();
  await expect(page.getByRole('article', { name: 'ACT reflection source', exact: true })).toHaveCount(0);
  await openView(page, 'Weekly Review');
  await expect(weekly.getByRole('article', { name: 'ACT reflection source', exact: true })).toHaveCount(0);
  await expect(page.getByRole('textbox', { name: /^Your notes/ })).toHaveValue('Fictional weekly notes remain independent of ACT inclusion.');
  expect((await snapshot(page)).guidedExercises![0].record.answers.value).toBe(VALUE);
});

test('clears retained journal-led ACT material while preserving authored value and path notes', async ({ page }) => {
  await approveAct(page);
  await stage(page, 'Your direction');
  await answer(page).fill(VALUE);
  await reflection(page).getByRole('button', { name: 'Pause', exact: true }).click();
  await page.getByRole('textbox', { name: 'My review notes', exact: true }).fill('A fictional note that survives generated-data removal.');
  await page.getByRole('button', { name: 'Save now', exact: true }).click();
  await page.locator('summary').filter({ hasText: 'Saved AI material' }).click();
  await page.getByRole('button', { name: 'Clear saved AI material', exact: true }).click();
  await page.getByRole('button', { name: 'Clear AI material', exact: true }).click();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(page.getByRole('textbox', { name: 'My review notes', exact: true })).toHaveValue('A fictional note that survives generated-data removal.');
  await expect(page.getByRole('textbox', { name: 'My reflection target', exact: true })).toHaveValue('My own fictional direction for this practice.');
  const saved = await snapshot(page);
  expect(saved.cbtPractices![0].record.analysis).toBeNull();
  expect(saved.guidedExercises![0].record.answers.value).toBe(VALUE);
  expect(saved.cbtPracticeHistory![saved.cbtPractices![0].record.id].every((version) => version.analysis === null)).toBe(true);
  await page.getByRole('button', { name: 'Open saved attempt', exact: true }).click();
  await stage(page, 'Your direction');
  await expect(answer(page)).toHaveValue(VALUE);
});

for (const presentation of [
  { name: 'light', theme: 'light', width: 1280, height: 860, textScale: 100 },
  { name: 'narrow-dark', theme: 'dark', width: 720, height: 560, textScale: 150 },
] as const) {
  test(`keeps reviewed ACT support and keyboard exits readable in ${presentation.name}`, async ({ page, browserName }) => {
    await page.setViewportSize({ width: presentation.width, height: presentation.height });
    await seedJournal(page, { preferences: { theme: presentation.theme, textScale: presentation.textScale } });
    await manual(page, 'Make room for a feeling');
    await stage(page, 'Making room');
    await expect(reflection(page).getByText(/does not mean agreeing with a thought or accepting harm/)).toBeVisible();
    await expectNoHorizontalOverflow(page, `ACT/${presentation.name}`);
    await expectNoSeriousViolations(page, `ACT/${presentation.name}`);
    await reflection(page).screenshot({ path: join(tmpdir(), `ttd-act-${browserName}-${presentation.name}.png`) });
    await answer(page).scrollIntoViewIfNeeded();
    await page.screenshot({ path: join(tmpdir(), `ttd-act-${browserName}-${presentation.name}-answer-viewport.png`) });
    const pause = reflection(page).getByRole('button', { name: 'Pause', exact: true });
    await tabTo(page, pause);
    await expect(pause).toBeInViewport({ ratio: 0.99 });
    await page.screenshot({ path: join(tmpdir(), `ttd-act-${browserName}-${presentation.name}-keyboard-viewport.png`) });
    await page.keyboard.press('Enter');
    await expect(page.getByRole('button', { name: 'Resume ACT reflection', exact: true })).toBeVisible();
  });
}

test('uses forced colours and reduced motion without hiding ACT answers or exits', async ({ page, browserName }) => {
  await page.emulateMedia({ forcedColors: 'active', reducedMotion: 'reduce' });
  await seedJournal(page, { preferences: { gentle: true } });
  await manual(page, 'Unhook from a thought');
  await answer(page).fill(ANSWER);
  await expect(reflection(page).getByRole('button', { name: 'Return to Journal', exact: true })).toBeVisible();
  await expectNoSeriousViolations(page, 'ACT high contrast and Gentle');
  await reflection(page).screenshot({ path: join(tmpdir(), `ttd-act-${browserName}-forced-colours.png`) });
  await reflection(page).getByRole('button', { name: 'Pause', exact: true }).click();
  await openView(page, 'Weekly Review');
  const sources = page.getByRole('region', { name: 'CBT and ACT reflection', exact: true });
  await expect(sources.getByRole('article', { name: 'ACT reflection source', exact: true })).toContainText('ACT · Unhook from a thought');
  await expect(sources).not.toContainText(/\d+ exercises? started/);
});
