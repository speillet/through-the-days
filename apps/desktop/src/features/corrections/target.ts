import type { Correction } from '../../api/types';

/** A checked correction with the exact source segment used for consent. */
export interface PendingCorrection extends Correction {
  expected: string;
}

/** Review needs text and ordinary edits, independently of the editor's representation. */
export interface CorrectionTarget {
  textSegments(): string[];
  isCurrent(correction: PendingCorrection): boolean;
  applyCorrections(corrections: readonly PendingCorrection[]): boolean[];
}

/** Keep neighbouring corrections aligned after an explicitly accepted edit. */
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
