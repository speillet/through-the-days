import { expect, expectNoSeriousViolations, openView, seedJournal, test } from './fixtures';

test('offline thought record resumes after reload, completes with optional answers and restores from trash', async ({ page }) => {
  await seedJournal(page, { folderChosen: true });
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'New thought record' }).click();
  // Multilingual fixture: fictional answer must remain exactly as authored.
  const answer = 'Une situation fictive. 日本語';
  await page.getByRole('textbox', { name: 'Your answer' }).fill(answer);
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await page.getByRole('textbox', { name: 'Your answer' }).fill('A fictional feeling.');
  await page.getByLabel('Emotion intensity (0–10), optional').selectOption('7');
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Resume thought record' })).toBeVisible();
  await page.reload();
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Resume thought record' }).click();
  await expect(page.getByRole('textbox', { name: 'Your answer' })).toHaveValue('A fictional feeling.');
  await page.getByRole('button', { name: 'Previous', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Your answer' })).toHaveValue(answer);
  await expectNoSeriousViolations(page, 'CBT exercise');
  await page.screenshot({ path: `/private/tmp/ttd-cbt-${test.info().project.name}-${test.info().title.startsWith('offline') ? 'thought' : 'plan'}.png`, fullPage: true });
  await page.getByRole('button', { name: 'Afterwards', exact: true }).click();
  await page.getByRole('button', { name: 'Complete thought record' }).click();
  await expect(page.getByRole('button', { name: 'Open thought record' })).toBeVisible();
  await page.getByRole('button', { name: 'Move worksheet to Trash' }).click();
  await page.getByRole('button', { name: 'Exercise trash', exact: true }).click();
  await page.getByRole('button', { name: 'Restore exercise' }).click();
  await page.getByRole('button', { name: 'Thought records', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Open thought record' })).toBeVisible();
});

test('small actions keep a prediction and a later explicit neutral outcome', async ({ page }) => {
  await seedJournal(page, { folderChosen: true, preferences: { gentle: true } });
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'New small action' }).click();
  await page.getByLabel('What small step would you like to try?').fill('Write a fictional outline.');
  await page.getByLabel('What do you predict might happen?').fill('Starting might feel difficult.');
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await expect(page.getByText(/Not reviewed/)).toBeVisible();
  await page.reload();
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Small actions', exact: true }).click();
  await page.getByRole('button', { name: 'Review small action' }).click();
  await expect(page.getByLabel('What do you predict might happen?')).toHaveValue('Starting might feel difficult.');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('notYet');
  await page.getByLabel('What would you like to remember or try differently?').fill('Try one line tomorrow.');
  await expectNoSeriousViolations(page, 'CBT exercise');
  await page.screenshot({ path: `/private/tmp/ttd-cbt-${test.info().project.name}-${test.info().title.startsWith('offline') ? 'thought' : 'plan'}.png`, fullPage: true });
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await expect(page.getByText(/Not yet/)).toBeVisible();
  await expect(page.getByText('Try one line tomorrow.')).toBeVisible();
});

test('weekly CBT sources and the optional timeline stay separate from journal actions and wins', async ({ page }) => {
  const { entry } = await import('./fixtures');
  const saved = entry('2026-11-22', 'morning', 'A synthetic original journal entry.', {
    actions: [{ id: crypto.randomUUID(), text: 'A reported synthetic action.', category: '' }],
    wins: [{ id: crypto.randomUUID(), text: 'A synthetic approved win.', origin: 'manual', includeInInsights: true }],
  });
  await seedJournal(page, { active: [saved], folderChosen: true });
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'New thought record' }).click();
  await page.getByRole('textbox', { name: 'Your answer' }).fill('A synthetic situation for weekly reflection.');
  await page.getByRole('button', { name: 'Afterwards', exact: true }).click();
  await page.getByRole('button', { name: 'Complete thought record' }).click();
  await page.getByRole('button', { name: 'New small action' }).click();
  await page.getByLabel('What small step would you like to try?').fill('A synthetic plan to review later.');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('notYet');
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await openView(page, 'Weekly Review');
  const cbt = page.getByRole('region', { name: 'CBT and ACT reflection' });
  await expect(cbt).toContainText('1 exercise started, 1 completed');
  await expect(cbt).toContainText('1 action plan');
  await expect(page.getByText('1 approved small win and 1 reported action.', { exact: true })).toBeVisible();
  await page.getByRole('textbox', { name: 'Your notes' }).fill('Keep these synthetic weekly notes.');
  await page.getByRole('button', { name: 'Save notes', exact: true }).click();
  await page.getByRole('button', { name: 'Recalculate local summary' }).click();
  await expect(page.getByLabel('Optional local summary')).toContainText('Not yet: 1');
  await expectNoSeriousViolations(page, 'Weekly Review with CBT sources');
  await openView(page, 'The Path So Far');
  const layer = page.getByRole('checkbox', { name: 'CBT and ACT exercises and action plans' });
  await expect(layer).not.toBeChecked();
  await layer.check();
  await expect(page.getByText('A synthetic plan to review later.', { exact: true })).toBeVisible();
  await expectNoSeriousViolations(page, 'CBT timeline layer');
  await page.screenshot({ path: `/private/tmp/ttd-milestone3-${test.info().project.name}-timeline.png`, fullPage: true });
  await page.getByRole('button', { name: 'Open action plan' }).click();
  await expect(page.getByLabel('What small step would you like to try?')).toHaveValue('A synthetic plan to review later.');
  await page.getByText('Include this plan in insights', { exact: true }).click();
  await expect(page.getByRole('switch', { name: 'Include this plan in insights' })).not.toBeChecked();
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await openView(page, 'Weekly Review');
  await expect(cbt.getByText('A synthetic plan to review later.', { exact: true })).toHaveCount(0);
  await expect(page.getByRole('textbox', { name: 'Your notes' })).toHaveValue('Keep these synthetic weekly notes.');
  await expect(page.getByText(/Sources changed/)).toBeVisible();
  await openView(page, 'The Path So Far');
  await expect(layer).toBeChecked();
  await expect(page.getByText('A synthetic plan to review later.', { exact: true })).toHaveCount(0);
});

test('Gentle view keeps qualitative CBT sources and neutral outcomes without numeric worksheet totals', async ({ page }) => {
  await seedJournal(page, { folderChosen: true, preferences: { gentle: true } });
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'New small action' }).click();
  await page.getByLabel('What small step would you like to try?').fill('A small fictional Gentle-view action.');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('notYet');
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await openView(page, 'Weekly Review');
  const cbt = page.getByRole('region', { name: 'CBT and ACT reflection' });
  await expect(cbt).toContainText('A small fictional Gentle-view action.');
  await expect(cbt).toContainText('Not yet');
  await expect(cbt.getByText(/\d+ worksheets? started/)).toHaveCount(0);
  await expectNoSeriousViolations(page, 'Gentle weekly CBT sources');
});
