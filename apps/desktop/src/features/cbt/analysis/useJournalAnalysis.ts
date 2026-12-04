// React/browser adapter: session logic knows neither browser events nor navigation guards.
import { useEffect, useMemo, useSyncExternalStore } from 'react';
import type { CbtPracticeCreated } from '../../../api/practice-types';
import { useCreationGuard } from '../creationGuard';
import { JournalAnalysisSession, type JournalAnalysisApi } from './session';

export function useJournalAnalysis(
  api: JournalAnalysisApi,
  date: string,
  entryId: string | undefined,
  onCreated: (created: CbtPracticeCreated) => void,
) {
  const session = useMemo(() => new JournalAnalysisSession(api, date, entryId), [api, date, entryId]);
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
    void session.start();
    return () => {
      window.removeEventListener('journal-changed', changed);
      window.removeEventListener('focus', focused);
      session.dispose();
    };
  }, [session]);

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
