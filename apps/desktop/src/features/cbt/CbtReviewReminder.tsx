import { useEffect, useRef, useState } from 'react';
import { toCommandError, useApi } from '../../api/client';
import type { CbtActionPlan, CbtOutcome } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { CBT_OUTCOMES } from '../../domain/cbt';
import { useNavigation } from '../../state/navigation';

/** One optional offer per mounted check-in. Consumption never implies an outcome. */
export function CbtReviewReminder({ enabled }: { enabled: boolean }) {
  const api = useApi();
  const { navigate } = useNavigation();
  const claim = useRef<Promise<CbtActionPlan | null> | null>(null);
  const [plan, setPlan] = useState<CbtActionPlan | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!enabled) return;
    let active = true;
    claim.current ??= api.cbtReviewReminders().then(async (plans) => {
      const due = plans[0];
      return due ? api.dismissCbtReviewReminder(due.id, due.revision) : null;
    });
    void claim.current.then((value) => { if (active) { setPlan(value); setError(null); } }, (caught) => { if (active) setError(toCommandError(caught).message); });
    return () => { active = false; };
  }, [api, enabled, attempt]);
  async function review(outcome: CbtOutcome) {
    if (!plan || busy) return;
    setBusy(true); setError(null);
    try { await api.saveCbtActionPlan({ ...plan, outcome }); setPlan(null); }
    catch (caught) { setError(toCommandError(caught).message); }
    finally { setBusy(false); }
  }
  if (!enabled || (!plan && !error)) return null;
  return <aside aria-label="Optional small-action review" className="checkin-card">
    {plan ? <><h3>Did you try that small step?</h3><p className="cbt-preserve">{plan.step || 'Your small action'}</p>
      <p>This optional reminder is shown once. You can skip it without recording a result.</p>
      <div className="settings-actions">{CBT_OUTCOMES.map((item) => <Button key={item.value} disabled={busy} onClick={() => void review(item.value)}>{item.label}</Button>)}
        <Button disabled={busy} variant="quiet" onClick={() => setPlan(null)}>Skip review</Button>
        <Button disabled={busy} variant="quiet" onClick={() => navigate('cbt', { planId: plan.id })}>Open small action</Button>
      </div></> : null}
    {error ? <><p role="alert">{error}</p>{!plan ? <Button onClick={() => { claim.current = null; setAttempt((value) => value + 1); }}>Retry review reminder</Button> : null}</> : null}
  </aside>;
}
