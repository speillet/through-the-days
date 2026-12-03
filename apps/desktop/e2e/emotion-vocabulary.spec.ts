// Compiled, offline journeys for the expanded catalogue. These tests use the
// public picker and saved journal, with fictional content only.

import type { Locator, Page } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { Emotion, EmotionFamily } from '../src/domain/emotions';
import {
  entry,
  expect,
  expectNoHorizontalOverflow,
  expectNoSeriousViolations,
  seedJournal,
  storedJournal,
  test,
} from './fixtures';

const TODAY = '2026-11-22';
// Deliberate multilingual fixture preserves the person's own French wording.
const CUSTOM_WORDS = 'Fixture fictive : à la fois tendue et tranquille 🌿';
const catalogue = JSON.parse(readFileSync(new URL('../../../crates/journal-core/assets/emotion-vocabulary.json', import.meta.url), 'utf8')) as {
  families: EmotionFamily[];
  emotions: Emotion[];
};
const EMOTIONS = catalogue.emotions;
const EMOTION_FAMILIES = catalogue.families;

function cloud(page: Page) {
  return page.getByRole('group', { name: 'Emotion word cloud', exact: true });
}

function search(page: Page) {
  return page.getByRole('textbox', { name: 'Search emotions', exact: true });
}

async function savedMorning(page: Page) {
  return (await storedJournal(page)).journal.entries.find(({ entry: item }) => item.date === TODAY && item.slot === 'morning')?.entry;
}

/** Check the real click target and visible text, rather than bypassing hit testing. */
async function chooseAtCentre(page: Page, word: Emotion) {
  const radio = cloud(page).getByRole('radio', { name: word.label, exact: true });
  await radio.scrollIntoViewIfNeeded();
  const geometry = await radio.evaluate((element) => {
    const bubble = element.closest('.emotion-bubble');
    const label = bubble?.querySelector('.emotion-bubble__label');
    if (!bubble || !label) throw new Error('An emotion needs a shaped target and a visible label.');
    const target = element.getBoundingClientRect();
    const text = label.getBoundingClientRect();
    const bubbleBox = bubble.getBoundingClientRect();
    const style = getComputedStyle(label);
    const topmost = document.elementFromPoint(target.x + target.width / 2, target.y + target.height / 2);
    return {
      target: { x: target.x, y: target.y, width: target.width, height: target.height },
      text: { left: text.left, right: text.right, top: text.top, bottom: text.bottom },
      bubble: { left: bubbleBox.left, right: bubbleBox.right, top: bubbleBox.top, bottom: bubbleBox.bottom },
      fontSize: Number.parseFloat(style.fontSize),
      hitId: topmost?.closest('.emotion-bubble')?.getAttribute('data-emotion'),
    };
  });
  expect(geometry.hitId, `${word.label}: its centre belongs to its own target`).toBe(word.id);
  expect(geometry.target.width, `${word.label}: target width`).toBeGreaterThanOrEqual(24);
  expect(geometry.target.height, `${word.label}: target height`).toBeGreaterThanOrEqual(24);
  expect(geometry.fontSize, `${word.label}: readable text`).toBeGreaterThanOrEqual(13);
  expect(geometry.text.left, `${word.label}: no left clipping`).toBeGreaterThanOrEqual(geometry.bubble.left - 0.5);
  expect(geometry.text.right, `${word.label}: no right clipping`).toBeLessThanOrEqual(geometry.bubble.right + 0.5);
  expect(geometry.text.top, `${word.label}: no top clipping`).toBeGreaterThanOrEqual(geometry.bubble.top - 0.5);
  expect(geometry.text.bottom, `${word.label}: no bottom clipping`).toBeLessThanOrEqual(geometry.bubble.bottom + 0.5);
  // Keep the real centre click and Playwright's stability/hit-test checks. In
  // WebKit a nested scroller's layout can precede its composited paint; a raw
  // mouse event immediately after scrollIntoView can still hit the old row.
  await radio.click({ position: { x: geometry.target.width / 2, y: geometry.target.height / 2 } });
  await expect(radio, `${word.label}: a real centre click chooses that word`).toBeChecked();
  await expect(radio).toHaveAccessibleDescription(word.description);
  return geometry;
}

async function expectSeparateTargets(scope: Locator) {
  const collisions = await scope.locator('.emotion-bubble').evaluateAll((bubbles) => {
    const targets = bubbles.map((bubble) => ({ id: bubble.getAttribute('data-emotion'), rect: bubble.getBoundingClientRect() }));
    const overlaps: string[] = [];
    for (let first = 0; first < targets.length; first += 1) {
      for (let second = first + 1; second < targets.length; second += 1) {
        const a = targets[first];
        const b = targets[second];
        if (Math.min(a.rect.right, b.rect.right) - Math.max(a.rect.left, b.rect.left) > 0.5
          && Math.min(a.rect.bottom, b.rect.bottom) - Math.max(a.rect.top, b.rect.top) > 0.5) {
          overlaps.push(`${a.id}/${b.id}`);
        }
      }
    }
    return overlaps;
  });
  expect(collisions, 'each shaped word has a separate target').toEqual([]);
}

for (const presentation of [
  { name: 'desktop-light', width: 1280, height: 860, textScale: 100, theme: 'light' },
  { name: 'narrow-enlarged-dark', width: 720, height: 560, textScale: 150, theme: 'dark' },
] as const) {
  for (const family of EMOTION_FAMILIES) {
    test(`reaches all 18 ${family.id} shapes at their centres in ${presentation.name}`, async ({ page, browserName }, testInfo) => {
      await page.setViewportSize({ width: presentation.width, height: presentation.height });
      const original = entry(TODAY, 'morning', 'Fictional words retained while exploring the emotion catalogue.', {
        mood: 0,
        energy: 2,
        emotion: 'calm',
        anotherEmotion: CUSTOM_WORDS,
      });
      await seedJournal(page, {
        active: [original],
        preferences: { textScale: presentation.textScale, theme: presentation.theme },
      });
      await page.getByRole('button', { name: `Explore ${family.label}`, exact: true }).click();
      await expect(cloud(page)).toHaveAttribute('data-view', 'family');
      const words = EMOTIONS.filter((word) => word.family === family.id);
      expect(words).toHaveLength(18);
      await expect(cloud(page).getByRole('radio')).toHaveCount(18);
      await expectSeparateTargets(cloud(page));
      await expectNoHorizontalOverflow(page, `${presentation.name}/${family.id}`);
      const screenshot = join(tmpdir(), `ttd-emotions-${browserName}-${presentation.name}-${family.id}.png`);
      await cloud(page).screenshot({ path: screenshot });

      const measurements = [];
      for (const word of words) measurements.push({ id: word.id, ...(await chooseAtCentre(page, word)) });
      await testInfo.attach('emotion-target-geometry', { body: JSON.stringify(measurements), contentType: 'application/json' });
      writeFileSync(screenshot.replace(/\.png$/, '.json'), JSON.stringify(measurements));
      await expect.poll(async () => (await savedMorning(page))?.emotion).toBe(words.at(-1)?.id);
      const result = await savedMorning(page);
      expect(result).toEqual({ ...original, revision: result?.revision, emotion: words.at(-1)?.id });
      await expectNoHorizontalOverflow(page, `after choosing/${presentation.name}/${family.id}`);
    });
  }
}

test('browses global label search and returns to the preceding query without saving an answer', async ({ page }) => {
  const original = entry(TODAY, 'morning', 'Fictional saved text before browsing.', {
    emotion: 'overwhelmed',
    anotherEmotion: CUSTOM_WORDS,
    mood: 0,
    energy: null,
  });
  await seedJournal(page, { active: [original] });
  await search(page).fill('  ENTHUS  ');
  await expect(cloud(page).getByRole('radio')).toHaveCount(1);
  const enthusiastic = cloud(page).getByRole('radio', { name: 'Enthusiastic', exact: true });
  await enthusiastic.hover();
  await enthusiastic.focus();
  await expect(enthusiastic).not.toBeChecked();
  await expect(page.getByText('Chosen:', { exact: false })).toContainText('Overwhelmed');
  await expect(page.getByRole('button', { name: 'Clear Overwhelmed', exact: true })).toBeVisible();
  await expect(page.getByRole('textbox', { name: 'Another emotion', exact: true })).toHaveValue(CUSTOM_WORDS);

  const explore = page.getByRole('button', { name: 'Explore Unpleasant, higher energy', exact: true });
  await explore.focus();
  await page.keyboard.press('Enter');
  await expect(cloud(page)).toHaveAttribute('data-view', 'family');
  await expect(search(page)).toHaveValue('');
  await expect(cloud(page).getByRole('radio')).toHaveCount(18);
  await search(page).fill('enthus');
  await expect(enthusiastic).toBeVisible();
  await expect(cloud(page).getByRole('radio')).toHaveCount(1);
  await page.getByRole('button', { name: 'Back to overview', exact: true }).focus();
  await page.keyboard.press('Enter');
  await expect(search(page)).toHaveValue('  ENTHUS  ');
  await expect(explore).toBeFocused();
  await expect(explore).toBeInViewport({ ratio: 1 });

  // Deliberate multilingual fixture is not translated into an English label.
  await search(page).fill('aucune émotion fictive');
  await expect(cloud(page).getByRole('radio')).toHaveCount(0);
  await expect(page.getByRole('status').filter({ hasText: /no emotions match/i })).toBeVisible();
  await page.getByRole('button', { name: 'Clear search', exact: true }).click();
  await expect(cloud(page)).toHaveAttribute('data-view', 'overview');
  await expect(cloud(page).getByRole('radio')).toHaveCount(36);
  await page.clock.fastForward(2_000);
  expect(await savedMorning(page)).toEqual(original);
});

test('reveals the focused saved word at the end of a narrow enlarged family without saving', async ({ page }) => {
  await page.setViewportSize({ width: 720, height: 560 });
  const original = entry(TODAY, 'morning', 'Fictional saved words before opening the last family choice.', {
    emotion: 'grounded',
    anotherEmotion: CUSTOM_WORDS,
    mood: 0,
    energy: null,
  });
  await seedJournal(page, {
    active: [original],
    preferences: { textScale: 150, theme: 'dark' },
  });
  const explore = page.getByRole('button', { name: 'Explore Pleasant, lower energy', exact: true });
  await explore.click();
  const grounded = cloud(page).getByRole('radio', { name: 'Grounded', exact: true });
  await expect(grounded).toBeFocused();
  await expect(grounded).toBeChecked();
  // Focus must reveal the word through both the clipped family list and the
  // main viewport, without a test-only scroll that could hide the regression.
  await expect(grounded).toBeInViewport({ ratio: 1 });
  await page.getByRole('button', { name: 'Back to overview', exact: true }).focus();
  await page.keyboard.press('Enter');
  await expect(explore).toBeFocused();
  // Nearest scrolling rounds fractional enlarged button edges to whole pixels.
  await expect(explore).toBeInViewport({ ratio: 0.99 });
  await page.clock.fastForward(2_000);
  expect(await savedMorning(page)).toEqual(original);
});

// Every case keeps the complete global result list. Splitting real clicks by
// family bounds each journey without truncating the query or raising timeouts.
for (const family of EMOTION_FAMILIES) {
  test(`reaches every ${family.id} global search match at its pointer centre`, async ({ page }) => {
    const original = entry(TODAY, 'morning', 'Fictional global search with independent saved answers.', {
      mood: 0,
      energy: null,
      anotherEmotion: CUSTOM_WORDS,
    });
    await seedJournal(page, { active: [original] });
    await page.getByRole('button', { name: 'Explore Unpleasant, lower energy', exact: true }).click();
    await search(page).fill('e');
    const globalMatches = EMOTIONS.filter((word) => word.label.toLowerCase().includes('e'));
    expect(globalMatches).toHaveLength(57);
    await expect(cloud(page).getByRole('radio')).toHaveCount(57);
    const familyMatches = globalMatches.filter((word) => word.family === family.id);
    expect(familyMatches.length).toBeGreaterThan(0);
    expect(familyMatches.length).toBeLessThanOrEqual(18);
    for (const word of familyMatches) await chooseAtCentre(page, word);
    await expect.poll(async () => (await savedMorning(page))?.emotion).toBe(familyMatches.at(-1)?.id);
    const result = await savedMorning(page);
    expect(result).toEqual({ ...original, revision: result?.revision, emotion: familyMatches.at(-1)?.id });
    await expectNoHorizontalOverflow(page, `global search/${family.id}`);
  });
}

test('keeps all 57 global matches and stable shapes while saving a keyboard choice independently', async ({ page }) => {
  const original = entry(TODAY, 'morning', 'Fictional search without a hidden result cap.', {
    mood: 0,
    energy: null,
    anotherEmotion: CUSTOM_WORDS,
  });
  await seedJournal(page, { active: [original] });
  await page.getByRole('button', { name: 'Explore Unpleasant, lower energy', exact: true }).click();
  const focusedShape = await cloud(page).locator('[data-emotion="disappointed"] path').getAttribute('d');
  await search(page).fill('e');
  const matches = EMOTIONS.filter((word) => word.label.toLowerCase().includes('e'));
  expect(matches).toHaveLength(57);
  const radios = cloud(page).getByRole('radio');
  await expect(radios).toHaveCount(57);
  expect(await radios.evaluateAll((elements) => elements.map((element) => (element as HTMLInputElement).value)))
    .toEqual(matches.map((word) => word.id));
  await expectSeparateTargets(cloud(page));
  expect(await cloud(page).locator('[data-emotion="disappointed"] path').getAttribute('d')).toBe(focusedShape);
  await search(page).fill('  OvErWhElMeD  ');
  const overwhelmed = cloud(page).getByRole('radio', { name: 'Overwhelmed', exact: true });
  await overwhelmed.focus();
  await page.keyboard.press('Space');
  await expect(overwhelmed).toBeChecked();
  await expect.poll(async () => (await savedMorning(page))?.emotion).toBe('overwhelmed');
  const result = await savedMorning(page);
  expect(result).toEqual({ ...original, revision: result?.revision, emotion: 'overwhelmed' });
  await page.reload();
  await expect(page.getByText('Chosen:', { exact: false })).toContainText('Overwhelmed');
  await expect(page.getByRole('textbox', { name: 'Another emotion', exact: true })).toHaveValue(CUSTOM_WORDS);
  await expect(page.getByRole('group', { name: 'Mood', exact: true }).getByRole('radio', { name: /^0,/ })).toBeChecked();
  await expect(page.getByRole('group', { name: 'How is my energy?', exact: true }).getByRole('radio', { checked: true })).toHaveCount(0);
});

test('retains explicit focus and selection with forced colours and reduced motion', async ({ page, browserName }) => {
  await page.emulateMedia({ forcedColors: 'active', reducedMotion: 'reduce' });
  await seedJournal(page, { active: [entry(TODAY, 'morning', 'Fictional high contrast practice.')] });
  await page.getByRole('button', { name: 'Explore Pleasant, higher energy', exact: true }).click();
  const enthusiastic = cloud(page).getByRole('radio', { name: 'Enthusiastic', exact: true });
  await enthusiastic.focus();
  await expect(enthusiastic).toBeFocused();
  await page.keyboard.press('Space');
  await expect(enthusiastic).toBeChecked();
  await expect(cloud(page).locator('[data-emotion="enthusiastic"] .emotion-bubble__check')).toBeVisible();
  const styles = await cloud(page).locator('[data-emotion="enthusiastic"]').evaluate((bubble) => ({
    outline: getComputedStyle(bubble).outlineStyle,
    outlineWidth: getComputedStyle(bubble).outlineWidth,
    filter: getComputedStyle(bubble.querySelector('.emotion-bubble__shape')!).filter,
    transition: getComputedStyle(bubble).transitionDuration,
    animation: getComputedStyle(bubble).animationDuration,
  }));
  expect(styles.outline).not.toBe('none');
  expect(Number.parseFloat(styles.outlineWidth)).toBeGreaterThanOrEqual(2);
  expect(styles.transition).toBe('0s');
  expect(styles.animation).toBe('0s');
  // WebKit exposes no forced-colour emulation; Chromium verifies the system fallback.
  if (browserName === 'chromium') expect(styles.filter).toBe('none');
  await cloud(page).screenshot({ path: join(tmpdir(), `ttd-emotions-${browserName}-forced-colours.png`) });
  await expectNoHorizontalOverflow(page, 'forced colours and reduced motion');
  await expectNoSeriousViolations(page, 'expanded emotion family in high contrast');
});
