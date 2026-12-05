// terminal-journal — Light Markdown writing, and journal-editor — Portable document fidelity:
// every document that the terminal's light Markdown produces (the shared fixture written by
// apps/terminal/tests/markdown.rs) opens in the desktop editor exactly, with nothing dropped.

import type { JSONContent } from '@tiptap/core';
import { describe, expect, it } from 'vitest';
import fixture from '../../../../terminal/tests/fixtures/markdown.json';
import { canEditExactly } from './content';

interface TerminalCase {
  name: string;
  text: string;
  document: JSONContent;
}

const cases = fixture as TerminalCase[];

describe('documents written in the terminal', () => {
  it('has cases to check', () => {
    expect(cases.length).toBeGreaterThan(10);
  });

  it.each(cases.map((terminalCase) => [terminalCase.name, terminalCase] as const))(
    '%s opens exactly in the desktop editor',
    (_name, terminalCase) => {
      expect(canEditExactly(terminalCase.document)).toBe(true);
    },
  );
});
