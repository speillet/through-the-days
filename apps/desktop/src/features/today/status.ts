// Neutral English status of a slot. An empty slot is simply "Not started":
// never a warning, a missing-entry count or a fabricated score. When completion
// is refused, the explanation names what is missing.

import type { Entry } from '../../api/types';
import { documentText, isBlank } from '../../domain/entry';

export type EntryStatus = 'notStarted' | 'draft' | 'complete';

export const ENTRY_STATUS_LABELS: Record<EntryStatus, string> = {
  notStarted: 'Not started',
  draft: 'Draft',
  complete: 'Complete',
};

export function entryStatus(entry: Entry | null | undefined): EntryStatus {
  if (!entry) return 'notStarted';
  return entry.complete ? 'complete' : 'draft';
}

/** What a completion request still needs, in plain English. */
export function completionExplanation(entry: Entry | null, showScores: boolean): string {
  const missing: string[] = [];
  if (!entry || isBlank(documentText(entry.document))) missing.push('some writing');
  if (!entry || entry.mood === null) missing.push('a mood score');
  if (!entry || entry.energy === null) missing.push('an energy score');
  if (missing.length === 0) return 'This entry could not be marked complete. It stays a draft.';
  const list = missing.length === 1 ? missing[0] : `${missing.slice(0, -1).join(', ')} and ${missing[missing.length - 1]}`;
  const scoresHidden =
    !showScores && (!entry || entry.mood === null || entry.energy === null)
      ? ' Scores are hidden at the moment; you can show them in Settings, under Writing.'
      : '';
  return `To mark this entry complete, add ${list}. It stays a draft until then, with everything kept.${scoresHidden}`;
}
