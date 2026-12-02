import { useCallback, useEffect, useRef } from 'react';
import { registerFlusher } from '../../state/flush';
import { useLeaveGuard } from '../../state/navigation';

/** Creation requires explicit confirmation, so pending text can block exit but never autosave a record. */
export function useCreationGuard(pending: boolean, explain: () => void) {
  const current = useRef({ pending, explain });
  current.current = { pending, explain };
  const flush = useCallback(() => {
    if (!current.current.pending) return true;
    current.current.explain();
    return false;
  }, []);
  useLeaveGuard(flush);
  useEffect(() => registerFlusher({ flush, hasPending: () => current.current.pending }), [flush]);
  return {
    release: () => {
      current.current.pending = false;
    },
  };
}
