// React/browser adapter: session logic knows neither browser events nor navigation guards.
import { useEffect, useMemo, useState, useSyncExternalStore } from 'react';
import type { CbtPracticeCreated } from '../../../api/practice-types';
import { useCreationGuard } from '../creationGuard';
import { JournalAnalysisSession, type JournalAnalysisApi } from './session';

export function useJournalAnalysis(
  api: JournalAnalysisApi,
  date: string,
  entryId: string | undefined,
  onCreated: (created: CbtPracticeCreated) => void,
) {
  // Today keeps advancing; an open analysis keeps the date and authored choices it started with.
  const [initialDate] = useState(date);
  const session = useMemo(() => new JournalAnalysisSession(api, initialDate), [api, initialDate]);
  const state = useSyncExternalStore(session.subscribe, session.current, session.current);
  const creation = useCreationGuard(state.targetEdited, session.explainLeaving);

  useEffect(() => {
    const changed = () => {
      void session.refresh('journalChanged');
    };
    const focused = () => {
      void session.refresh('focus');
    };
    window.addEventListener('journal-changed', changed);
    window.addEventListener('focus', focused);
    void session.start({ entryId });
    return () => {
      window.removeEventListener('journal-changed', changed);
      window.removeEventListener('focus', focused);
      session.dispose();
    };
  }, [session, entryId]);

  async function save() {
    const created = await session.save();
    if (created) {
      creation.release();
      onCreated(created);
    }
  }
  function discard() {
    creation.release();
    session.discard();
  }
  return { state, session, save, discard };
}
