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
  refreshOpenaiCorrections(): Promise<void>;
  setStatus(status: AiStatus): void;
  refresh(): Promise<void>;
}

const AiContext = createContext<AiContextValue | null>(null);

export function AiProvider({ children }: { children?: ReactNode }) {
  const api = useAiPort();
  const [status, updateClaude] = useState<AiStatus | null>(null);
  const [openaiCorrections, updateOpenai] = useState<AiStatus | null>(null);
  const claudeRead = useRef(0);
  const openaiRead = useRef(0);
  const setStatus = useCallback((next: AiStatus) => {
    claudeRead.current++;
    updateClaude(next);
  }, []);
  const refreshOpenaiCorrections = useCallback(async () => {
    const read = ++openaiRead.current;
    const next = await api.openaiCorrectionStatus().catch(() => null);
    if (read === openaiRead.current) updateOpenai(next);
  }, [api]);
  const refresh = useCallback(async () => {
    const read = ++claudeRead.current;
    const next = await api.aiStatus().catch(() => null);
    if (read === claudeRead.current) updateClaude(next);
  }, [api]);

  useEffect(() => {
    void refresh();
    void refreshOpenaiCorrections();
  }, [refresh, refreshOpenaiCorrections]);

  const value = useMemo(
    () => ({ status, setStatus, refresh, openaiCorrections, refreshOpenaiCorrections }),
    [status, setStatus, refresh, openaiCorrections, refreshOpenaiCorrections],
  );
  return <AiContext.Provider value={value}>{children}</AiContext.Provider>;
}

export function useAi(): AiContextValue {
  const value = useContext(AiContext);
  if (!value) throw new Error('useAi must be used inside <AiProvider>.');
  return value;
}
