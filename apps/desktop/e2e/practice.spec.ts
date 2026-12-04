import { entry, expect, expectNoSeriousViolations, openView, seedJournal, test } from './fixtures';
import type { Page } from '@playwright/test';

const FIRST = 'I put the fictional draft aside.';
const SECOND = 'I put off the fictional draft again.';
async function selectedPreview(page: Page) {
  await seedJournal(page, {
    active: [
      entry('2026-11-21', 'evening', FIRST, {
        reflection: {
          intention: '',
          proudOf: '',
          difficulty: 'An unselected fictional difficulty.',
          nextStep: '',
          helped: '',
          learned: '',
        },
      }),
      entry('2026-11-22', 'morning', SECOND),
    ],
  });
  await page.goto('/e2e/practice-harness.html');
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Analyse journal for CBT' }).click();
  await page.getByRole('checkbox', { name: '2026-11-21 · Evening · Writing' }).check();
  await page.getByRole('checkbox', { name: '2026-11-22 · Morning · Writing' }).check();
  await page.getByRole('button', { name: 'Preview journal analysis' }).click();
  await expect(page.getByRole('heading', { name: 'Review before sending' })).toBeVisible();
}
async function acceptedExercise(page: Page, editTarget = true) {
  await selectedPreview(page);
  await expect(page.getByText('An unselected fictional difficulty.', { exact: true })).toHaveCount(
    0,
  );
  await page.getByRole('button', { name: 'Send selected journal text' }).click();
  await expect(page.getByRole('heading', { name: 'Possible connection 1' })).toBeVisible();
  await expectNoSeriousViolations(page, 'journal-derived hypothesis');
  await page.getByRole('button', { name: 'Choose this hypothesis' }).click();
  if (editTarget)
    await page
      .getByRole('textbox', { name: 'My reflection target' })
      .fill('My own fictional target: open the draft gently.');
  await page.getByRole('button', { name: 'Save practice path' }).click();
  await expect(
    page.getByRole('heading', {
      name: 'A small action, then a chance to learn',
    }),
  ).toBeVisible();
}

test('selected journal text leads to approved practice and separate later attempts', async ({
  page,
  context,
}) => {
  await selectedPreview(page);
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '0');
  await expectNoSeriousViolations(page, 'exact journal send preview');
  await page.getByRole('button', { name: 'Cancel send preview' }).click();
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '0');
  await page.getByRole('button', { name: 'Preview journal analysis' }).click();
  await page.getByRole('button', { name: 'Send selected journal text' }).click();
  await page.getByRole('button', { name: 'Choose this hypothesis' }).click();
  await page
    .getByRole('textbox', { name: 'My reflection target' })
    .fill('My own fictional target: open the draft gently.');
  await page.getByRole('button', { name: 'Save practice path' }).click();
  await page
    .getByLabel('What small step would you like to try?')
    .fill('Open the fictional draft for one minute.');
  await page.getByLabel('What do you predict might happen?').fill('Opening it may feel difficult.');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('notYet');
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await expect(page.getByRole('heading', { name: 'Practice path', exact: true })).toBeVisible();
  await page.getByLabel('My review notes').fill('A fictional observation to keep across trials.');
  await page.getByRole('button', { name: 'Save now' }).click();
  await page.getByLabel('Attempt date').fill('2026-11-23');
  await page.getByRole('button', { name: 'Start another attempt' }).click();
  await expect(page.getByRole('combobox', { name: 'What happened?', exact: true })).toHaveValue('');
  await page
    .getByLabel('What small step would you like to try?')
    .fill('Revise the first fictional paragraph.');
  await page.getByRole('combobox', { name: 'What happened?', exact: true }).selectOption('done');
  await page
    .getByLabel('What did you try or observe?')
    .fill('I opened the draft and revised that paragraph.');
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await expect(page.getByRole('button', { name: 'Open saved attempt' })).toHaveCount(2);
  await expect(page.getByText(/2026-11-22 · Not yet/)).toBeVisible();
  await expect(page.getByText(/2026-11-23 · Done/)).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('data-journal-fixture-calls', '1');
  await expectNoSeriousViolations(page, 'flexible dated practice');
  await page.reload();
  await openView(page, 'CBT & ACT Exercises');
  await context.setOffline(true);
  await page.getByRole('button', { name: 'Practice paths', exact: true }).click();
  await page.getByRole('button', { name: 'Open practice path' }).click();
  await expect(page.getByLabel('My review notes')).toHaveValue(
    'A fictional observation to keep across trials.',
  );
  await expect(page.getByRole('button', { name: 'Open saved attempt' })).toHaveCount(2);
});

test('source exclusion hides retained AI material and preserves authored practice notes', async ({
  page,
}) => {
  await acceptedExercise(page, false);
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await page.getByLabel('My review notes').fill('Keep this independently authored fictional note.');
  await page.getByRole('button', { name: 'Save now' }).click();
  await page.locator('summary').filter({ hasText: 'Selected AI hypothesis and sources' }).click();
  await page
    .getByRole('button', {
      name: '2026-11-21 · Evening · Writing',
      exact: true,
    })
    .first()
    .click();
  await expect(
    page.getByRole('heading', {
      name: 'Saturday 21 November 2026',
      exact: true,
    }),
  ).toBeVisible();
  await openView(page, 'Weekly Review');
  await page
    .getByRole('region', { name: /Evening entry from/ })
    .getByLabel('Include in insights and timelines')
    .click();
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Practice paths', exact: true }).click();
  await page.getByRole('button', { name: 'Open practice path' }).click();
  await expect(page.getByLabel('My review notes')).toHaveValue(
    'Keep this independently authored fictional note.',
  );
  await expect(page.getByLabel('My reflection target')).toHaveValue('');
  await expect(page.getByText(FIRST, { exact: true })).toHaveCount(0);
  await expectNoSeriousViolations(page, 'practice after source exclusion');
});

test('Explore with CBT starts with the saved entry choice before creating an exercise', async ({
  page,
}) => {
  await seedJournal(page, {
    active: [entry('2026-11-22', 'morning', 'A fictional source for optional reflection.')],
  });
  await page.getByRole('button', { name: 'Explore with CBT or ACT' }).click();
  await expect(page.getByRole('heading', { name: 'Start from your journal' })).toBeVisible();
  await expect(
    page.getByRole('checkbox', { name: '2026-11-22 · Morning · Writing' }),
  ).toBeChecked();
  await expect(page.getByRole('button', { name: 'Preview journal analysis' })).toBeDisabled();
  await page.getByRole('button', { name: 'Start a manual thought record' }).click();
  await expect(
    page.getByRole('heading', { name: 'What happened, and when and where?' }),
  ).toBeVisible();
});

test('clearing saved AI material keeps authored target, notes and exercises', async ({ page }) => {
  await acceptedExercise(page);
  await page.getByRole('button', { name: 'Save and return to exercises' }).click();
  await page
    .getByLabel('My review notes')
    .fill('My fictional note survives generated-data removal.');
  await page.locator('summary').filter({ hasText: 'Saved AI material' }).click();
  await page.getByRole('button', { name: 'Clear saved AI material' }).click();
  await page.getByRole('button', { name: 'Clear AI material', exact: true }).click();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(page.getByLabel('My reflection target')).toHaveValue(
    'My own fictional target: open the draft gently.',
  );
  await expect(page.getByLabel('My review notes')).toHaveValue(
    'My fictional note survives generated-data removal.',
  );
  await expect(page.getByRole('button', { name: 'Open saved attempt' })).toHaveCount(1);
  await expect(
    page.locator('summary').filter({ hasText: 'Selected AI hypothesis and sources' }),
  ).toHaveCount(0);
  await page.reload();
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Practice paths', exact: true }).click();
  await page.getByRole('button', { name: 'Open practice path' }).click();
  await expect(page.getByLabel('My review notes')).toHaveValue(
    'My fictional note survives generated-data removal.',
  );
});
