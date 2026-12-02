// Plain-text segments of the writing for a correction request, and accepted corrections
// applied as ordinary edits. A segment is one textblock: a paragraph or heading, including
// those inside list items and quotes; a hard break is a line break. Offsets count UTF-16 code
// units, as editor positions do, so offset k of a segment is position from + k.

import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import type { EditorState, Transaction } from '@tiptap/pm/state';
import type { Correction } from '../../api/types';

export interface TextSegment {
  text: string;
  /** Editor position of the segment's first character. */
  from: number;
}

/** A correction still to review, with the text of its segment that it applies to. */
export interface PendingCorrection extends Correction {
  expected: string;
}

export function textSegments(doc: ProseMirrorNode): TextSegment[] {
  const segments: TextSegment[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    segments.push({ text: node.textBetween(0, node.content.size, '\n', '\n'), from: pos + 1 });
    return false;
  });
  return segments;
}

/**
 * Where the segment a correction was made for is now: at the same index when its text is
 * unchanged, otherwise the only segment with that text (after a paragraph was added or removed
 * elsewhere). Null when it changed or cannot be told apart: the correction is out of date.
 */
function locate(segments: TextSegment[], correction: PendingCorrection): TextSegment | null {
  const same = segments[correction.segment];
  if (same?.text === correction.expected) return same;
  const matching = segments.filter((segment) => segment.text === correction.expected);
  return matching.length === 1 ? matching[0] : null;
}

/** Whether the passage a correction was made for is still exactly as it was. */
export function isCurrent(doc: ProseMirrorNode, correction: PendingCorrection): boolean {
  const segment = locate(textSegments(doc), correction);
  return segment !== null && segment.text.slice(correction.start, correction.end) === correction.original;
}

function isHighSurrogate(code: number): boolean {
  return code >= 0xd800 && code <= 0xdbff;
}

function isLowSurrogate(code: number): boolean {
  return code >= 0xdc00 && code <= 0xdfff;
}

interface Change {
  from: number;
  to: number;
  text: string;
}

/** The characters `correction` replaces in `doc`, or null when its passage changed. */
function changeFor(doc: ProseMirrorNode, correction: PendingCorrection): Change | null {
  const segment = locate(textSegments(doc), correction);
  if (!segment || segment.text.slice(correction.start, correction.end) !== correction.original) return null;
  const { original, replacement } = correction;
  let prefix = 0;
  while (prefix < original.length && prefix < replacement.length && original[prefix] === replacement[prefix]) {
    prefix += 1;
  }
  if (prefix > 0 && isHighSurrogate(original.charCodeAt(prefix - 1))) prefix -= 1;
  let suffix = 0;
  while (
    suffix < original.length - prefix &&
    suffix < replacement.length - prefix &&
    original[original.length - 1 - suffix] === replacement[replacement.length - 1 - suffix]
  ) {
    suffix += 1;
  }
  if (suffix > 0 && isLowSurrogate(original.charCodeAt(original.length - suffix))) suffix -= 1;
  return {
    from: segment.from + correction.start + prefix,
    to: segment.from + correction.end - suffix,
    text: replacement.slice(prefix, replacement.length - suffix),
  };
}

/**
 * One edit that accepts every correction whose passage is unchanged, with which ones it
 * accepted. Only the characters that differ are replaced, and the new ones take the marks of
 * the text they replace, so bold, italic or a list item stay as they were and no mark is added.
 * Nothing else in the transaction is special: autosave, revisions and undo treat it like typing,
 * and one undo reverts it.
 */
export function correctionsTransaction(
  state: EditorState,
  corrections: readonly PendingCorrection[],
): { transaction: Transaction; applied: boolean[] } | null {
  const changes = corrections.map((correction) => changeFor(state.doc, correction));
  const ordered = changes
    .filter((change): change is Change => change !== null)
    // At a shared boundary replace/delete the following passage before inserting
    // at its start, so the insertion cannot become the next change's old text.
    .sort((a, b) => b.from - a.from || b.to - a.to);
  if (ordered.length === 0) return null;
  const { tr } = state;
  // From the end of the document, so earlier positions stay valid.
  for (const { from, to, text } of ordered) {
    if (text === '') {
      tr.delete(from, to);
      continue;
    }
    const $from = state.doc.resolve(from);
    const marks = from === to ? $from.marks() : ($from.marksAcross(state.doc.resolve(to)) ?? $from.marks());
    tr.replaceWith(from, to, state.schema.text(text, marks));
  }
  return { transaction: tr, applied: changes.map((change) => change !== null) };
}

/**
 * The corrections once `accepted` is applied: those of its segment expect the corrected text,
 * and those after it move by the length it changed, so they stay current.
 */
export function afterAccepting<T extends PendingCorrection>(accepted: PendingCorrection, others: T[]): T[] {
  const delta = accepted.replacement.length - accepted.original.length;
  const expected =
    accepted.expected.slice(0, accepted.start) + accepted.replacement + accepted.expected.slice(accepted.end);
  return others.map((other) => {
    if (other.segment !== accepted.segment || other.expected !== accepted.expected) return other;
    const shift = other.start >= accepted.end ? delta : 0;
    return { ...other, expected, start: other.start + shift, end: other.end + shift };
  });
}
