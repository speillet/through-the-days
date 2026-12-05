// AI connection status, shared by Settings and the views that offer AI actions. It is read
// once when the journal opens and replaced by the status each AI command returns. The key
// itself never reaches the interface.

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react';
import { useAiPort } from '../api/client';
import type { AiStatus } from '../api/types';

export interface AiContextValue {
  /** Null until the first status arrives, or when it could not be read. */
  status: AiStatus | null;
  setStatus(status: AiStatus): void;
  refresh(): Promise<void>;
}

const AiContext = createContext<AiContextValue | null>(null);

export function AiProvider({ children }: { children?: ReactNode }) {
  const api = useAiPort();
  const [status, setStatus] = useState<AiStatus | null>(null);

  const refresh = useCallback(async () => {
    try {
      setStatus(await api.aiStatus());
    } catch {
      // AI stays unavailable; writing never depends on it.
      setStatus(null);
    }
  }, [api]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const value = useMemo(() => ({ status, setStatus, refresh }), [status, refresh]);
  return <AiContext.Provider value={value}>{children}</AiContext.Provider>;
}

export function useAi(): AiContextValue {
  const value = useContext(AiContext);
  if (!value) throw new Error('useAi must be used inside <AiProvider>.');
  return value;
}
