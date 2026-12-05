import { useEffect, useRef, useState } from 'react';
import { usePracticePort } from '../../api/client';
import { Button } from '../../components/Button';
export function PracticeContext({ id, onBack }: { id: string; onBack(): void }) {
  const api = usePracticePort(),
    [target, setTarget] = useState<string | null>(null),
    serial = useRef(0);
  useEffect(() => {
    const load = async () => {
      const token = ++serial.current;
      setTarget(null);
      try {
        const path = await api.cbtPractice(id);
        if (token === serial.current) setTarget(path.target);
      } catch {
        if (token === serial.current) setTarget('');
      }
    };
    void load();
    window.addEventListener('journal-changed', load);
    window.addEventListener('focus', load);
    return () => {
      serial.current++;
      window.removeEventListener('journal-changed', load);
      window.removeEventListener('focus', load);
    };
  }, [api, id]);
  return (
    <aside className="cbt-practice-context" aria-label="Practice context">
      <p className="reading-meta">Part of your practice path</p>
      {target ? <p className="cbt-preserve">{target}</p> : null}
      <Button variant="quiet" onClick={onBack}>
        Return to practice path
      </Button>
    </aside>
  );
}
