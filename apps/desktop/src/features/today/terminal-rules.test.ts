// terminal-journal — Complete check-in in the terminal / Gentle view and Completing an entry:
// the terminal's display rules (apps/terminal/src/rules.rs) give the same results as the
// desktop's, using the shared fixture that apps/terminal/tests/rules.rs checks.

import type { JSONContent } from '@tiptap/core';
import { describe, expect, it } from 'vitest';
import type { Depth, Entry } from '../../api/types';
import fixture from '../../../../terminal/tests/fixtures/rules.json';
import { DEPTH_OPTIONS } from '../../domain/copy';
import { DEFAULT_PREFERENCES, visibilityFor } from '../../domain/preferences';
import { ENTRY_STATUS_LABELS, completionExplanation, entryStatus } from './status';

interface Rules {
  visibility: {
    preferences: { gentle: boolean; showScores: boolean; showDurations: boolean };
    visibility: { scores: boolean; durations: boolean; completionPrompts: boolean };
  }[];
  depths: { id: Depth; label: string; duration: string; next: Depth }[];
  statuses: { entry: { complete: boolean } | null; label: string }[];
  completion: {
    entry: { document: JSONContent; mood: number | null; energy: number | null } | null;
    showScores: boolean;
    explanation: string;
  }[];
}

const rules = fixture as Rules;

describe('the terminal display rules', () => {
  it('hide what the preferences and Gentle view hide', () => {
    expect(rules.visibility).toHaveLength(8);
    for (const { preferences, visibility } of rules.visibility) {
      const { scores, durations, completionPrompts } = visibilityFor({ ...DEFAULT_PREFERENCES, ...preferences });
      expect({ scores, durations, completionPrompts }).toEqual(visibility);
    }
  });

  it('name the writing depths and their durations in the desktop order', () => {
    expect(rules.depths.map(({ id, label, duration }) => ({ id, label, duration }))).toEqual(
      DEPTH_OPTIONS.map(({ id, label, duration }) => ({ id, label, duration })),
    );
    rules.depths.forEach((depth, index) => {
      expect(depth.next).toBe(DEPTH_OPTIONS[(index + 1) % DEPTH_OPTIONS.length].id);
    });
  });

  it('describe an entry status neutrally', () => {
    for (const { entry, label } of rules.statuses) {
      expect(ENTRY_STATUS_LABELS[entryStatus(entry as Entry | null)]).toBe(label);
    }
  });

  it.each(rules.completion.map((completion, index) => [index, completion] as const))(
    'explain completion case %i the same way',
    (_index, { entry, showScores, explanation }) => {
      expect(completionExplanation(entry as Entry | null, showScores)).toBe(explanation);
    },
  );
});
