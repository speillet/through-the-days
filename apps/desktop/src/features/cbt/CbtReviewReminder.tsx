import { useCallback, useEffect, useRef, useState } from 'react';
import { toCommandError, usePracticePort } from '../../api/client';
import type { CbtActionPlan, CbtOutcome } from '../../api/cbt-types';
import { Button } from '../../components/Button';
import { CBT_OUTCOMES } from '../../domain/cbt';
import { useNavigation } from '../../state/navigation';
import { usePreferences } from '../../state/preferences';

/** An off-screen check-in must not consume the person's one optional offer. */
export function CbtReviewReminder({ enabled }: { enabled: boolean }) {
  const api = usePracticePort(),
    { navigate } = useNavigation(),
    { preferences } = usePreferences();
  const active = enabled && !preferences.gentle;
  const claim = useRef<Promise<CbtActionPlan> | null>(null);
  const mounted = useRef(false),
    generation = useRef(0),
    card = useRef<HTMLElement>(null);
  const [plan, setPlan] = useState<CbtActionPlan | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!active) return;
    mounted.current = true;
    const token = ++generation.current;
    claim.current = null;
    void api.cbtReviewReminders().then(
      (plans) => {
        if (mounted.current && token === generation.current) {
          setPlan(plans[0] ?? null);
          setError(null);
        }
      },
      (caught) => {
        if (mounted.current && token === generation.current)
          setError(toCommandError(caught).message);
      },
    );
    return () => {
      mounted.current = false;
      generation.current++;
    };
  }, [api, active, attempt]);
  const consume = useCallback(async () => {
    if (!plan) return null;
    const token = generation.current;
    claim.current ??= api.dismissCbtReviewReminder(plan.id, plan.revision);
    try {
      const claimed = await claim.current;
      if (mounted.current && token === generation.current) {
        setPlan(claimed);
        setError(null);
      }
      return claimed;
    } catch (caught) {
      claim.current = null;
      if (mounted.current && token === generation.current) setError(toCommandError(caught).message);
      return null;
    }
  }, [api, plan]);
  useEffect(() => {
    if (
      !active ||
      !plan ||
      plan.reminderConsumedAt !== null ||
      !card.current ||
      typeof IntersectionObserver === 'undefined'
    )
      return;
    let visible = false;
    const offer = () => {
      if (visible && document.visibilityState === 'visible') void consume();
    };
    const observer = new IntersectionObserver(
      (entries) => {
        visible = entries.some((entry) => entry.isIntersecting && entry.intersectionRatio >= 0.25);
        offer();
      },
      { threshold: 0.25 },
    );
    observer.observe(card.current);
    document.addEventListener('visibilitychange', offer);
    return () => {
      observer.disconnect();
      document.removeEventListener('visibilitychange', offer);
    };
  }, [active, plan, consume]);
  async function review(outcome: CbtOutcome) {
    if (!plan || busy) return;
    setBusy(true);
    setError(null);
    try {
      const claimed = await consume();
      if (!claimed || !mounted.current) return;
      await api.saveCbtActionPlan({ ...claimed, outcome });
      if (mounted.current) setPlan(null);
    } catch (caught) {
      if (mounted.current) setError(toCommandError(caught).message);
    } finally {
      if (mounted.current) setBusy(false);
    }
  }
  async function leave(open: boolean) {
    if (!plan || busy) return;
    setBusy(true);
    const claimed = await consume();
    if (claimed && mounted.current) {
      setPlan(null);
      if (open) navigate('cbt', { planId: claimed.id });
    }
    if (mounted.current) setBusy(false);
  }
  if (!active || (!plan && !error)) return null;
  return (
    <aside ref={card} aria-label="Optional small-action review" className="checkin-card">
      {plan ? (
        <>
          <h3>Did you try that small step?</h3>
          <p className="cbt-preserve">{plan.step || 'Your small action'}</p>
          <p>This optional reminder is shown once. You can skip it without recording a result.</p>
          <div className="settings-actions">
            {CBT_OUTCOMES.map((item) => (
              <Button key={item.value} disabled={busy} onClick={() => void review(item.value)}>
                {item.label}
              </Button>
            ))}
            <Button disabled={busy} variant="quiet" onClick={() => void leave(false)}>
              Skip review
            </Button>
            <Button disabled={busy} variant="quiet" onClick={() => void leave(true)}>
              Open small action
            </Button>
          </div>
        </>
      ) : null}
      {error ? (
        <>
          <p role="alert">{error}</p>
          {!plan ? (
            <Button
              onClick={() => {
                claim.current = null;
                setAttempt((value) => value + 1);
              }}
            >
              Retry review reminder
            </Button>
          ) : null}
        </>
      ) : null}
    </aside>
  );
}
