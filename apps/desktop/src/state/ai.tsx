// AI connection status, shared by Settings and the views that offer AI actions. It is read
// once when the journal opens and replaced by the status each AI command returns. The key
// itself never reaches the interface.

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { useAiPort } from '../api/client';
import type { AiStatus } from '../api/types';

export interface AiContextValue {
  /** Null until the first status arrives, or when it could not be read. */
  status: AiStatus | null;
  openaiCorrections: AiStatus | null;
  openrouter: AiStatus | null;
  refreshOpenrouter(): Promise<void>;
  refreshOpenaiCorrections(): Promise<void>;
  setStatus(status: AiStatus): void;
  refresh(): Promise<void>;
}

const AiContext = createContext<AiContextValue | null>(null);

/** Ignore a slow status read after a newer check, change or removal. */
function useConnection(readStatus: () => Promise<AiStatus>) {
  const [status, update] = useState<AiStatus | null>(null);
  const generation = useRef(0);
  const setStatus = useCallback((next: AiStatus) => {
    generation.current++;
    update(next);
  }, []);
  const refresh = useCallback(async () => {
    const read = ++generation.current;
    const next = await readStatus().catch(() => null);
    if (read === generation.current) update(next);
  }, [readStatus]);

  useEffect(() => {
    void refresh();
  }, [refresh]);
  return { status, setStatus, refresh };
}

export function AiProvider({ children }: { children?: ReactNode }) {
  const api = useAiPort();
  const { status, setStatus, refresh } = useConnection(api.aiStatus);
  const { status: openaiCorrections, refresh: refreshOpenaiCorrections } = useConnection(api.openaiCorrectionStatus);
  const { status: openrouter, refresh: refreshOpenrouter } = useConnection(api.openrouterStatus);

  const value = useMemo(
    () => ({ status, setStatus, refresh, openaiCorrections, refreshOpenaiCorrections, openrouter, refreshOpenrouter }),
    [status, setStatus, refresh, openaiCorrections, refreshOpenaiCorrections, openrouter, refreshOpenrouter],
  );
  return <AiContext.Provider value={value}>{children}</AiContext.Provider>;
}

export function useAi(): AiContextValue {
  const value = useContext(AiContext);
  if (!value) throw new Error('useAi must be used inside <AiProvider>.');
  return value;
}
