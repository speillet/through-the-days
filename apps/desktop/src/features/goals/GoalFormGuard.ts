import { useEffect, useRef } from "react";
import { registerFlusher } from "../../state/flush";
import { useLeaveGuard } from "../../state/navigation";
/** Creation and confirmed events are explicit: background flushes never invent them. */
export function useGoalFormGuard(pending: boolean, warn: () => void) {
  const latest = useRef({ pending, warn });
  latest.current = { pending, warn };
  useLeaveGuard(() => {
    if (latest.current.pending) {
      latest.current.warn();
      return false;
    }
    return true;
  });
  useEffect(
    () =>
      registerFlusher({
        hasPending: () => latest.current.pending,
        flush: (reason) => {
          if (reason !== "background" && latest.current.pending)
            latest.current.warn();
        },
      }),
    [],
  );
}
