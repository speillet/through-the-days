// terminal-journal — Complete check-in in the terminal / Morning and Evening questions, Gentle
// view and Completing an entry: the terminal's display and check-in rules
// (apps/terminal/src/rules.rs) give the same results as the desktop's, using the shared fixture
// that apps/terminal/tests/rules.rs checks.

import type { JSONContent } from '@tiptap/core';
import { describe, expect, it } from 'vitest';
import type { Depth, Entry, Slot } from '../../api/types';
import fixture from '../../../../terminal/tests/fixtures/rules.json';
import { ACTION_CATEGORIES } from '../../domain/actions';
import { DEPTH_OPTIONS } from '../../domain/copy';
import { quadrantFor } from '../../domain/emotions';
import { DEFAULT_PREFERENCES, visibilityFor } from '../../domain/preferences';
import { ENERGY_SCALE, MOOD_SCALE, PRIDE_SCALE, PROGRESS_SCALE, type ScaleWording } from '../checkin/scales';
import { checkInStages } from '../checkin/stages';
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
  checkIn: {
    stages: { slot: Slot; showScores: boolean; intention: boolean; stages: { id: string; title: string }[] }[];
    scales: {
      name: 'mood' | 'energy' | 'pride' | 'progress';
      legend: string;
      hint: string;
      min: number;
      max: number;
      captions: { start: string; middle: string | null; end: string };
      describe: (string | null)[];
      clearLabel: string;
    }[];
    actions: { id: string; label: string }[];
    quadrants: { mood: number | null; energy: number | null; family: string | null }[];
  };
}

const SCALES: Record<Rules['checkIn']['scales'][number]['name'], ScaleWording> = {
  mood: MOOD_SCALE,
  energy: ENERGY_SCALE,
  pride: PRIDE_SCALE,
  progress: PROGRESS_SCALE,
};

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

  it('order the check-in stages by slot, scores and a recorded intention', () => {
    expect(rules.checkIn.stages).toHaveLength(8);
    for (const { slot, showScores, intention, stages } of rules.checkIn.stages) {
      expect(checkInStages(slot, showScores, { intention })).toEqual(stages);
    }
  });

  it('word the four scales the same way', () => {
    expect(rules.checkIn.scales.map(({ name }) => name)).toEqual(['mood', 'energy', 'pride', 'progress']);
    for (const { name, describe, captions, ...wording } of rules.checkIn.scales) {
      const scale = SCALES[name];
      expect({ legend: scale.legend, hint: scale.hint, min: scale.min, max: scale.max, clearLabel: scale.clearLabel }).toEqual(
        wording,
      );
      expect({ middle: null, ...scale.captions }).toEqual(captions);
      const values = Array.from({ length: scale.max - scale.min + 1 }, (_, index) => scale.min + index);
      expect(values.map((value) => scale.describe(value))).toEqual(describe);
    }
  });

  it('offer the same activities and feeling areas', () => {
    expect(rules.checkIn.actions).toEqual(ACTION_CATEGORIES.map(({ id, label }) => ({ id, label })));
    for (const { mood, energy, family } of rules.checkIn.quadrants) {
      expect(quadrantFor(mood, energy)).toBe(family);
    }
  });
});
