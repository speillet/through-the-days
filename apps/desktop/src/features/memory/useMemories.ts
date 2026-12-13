import { useCallback, useEffect, useRef, useState } from "react";
import type {
  MemoryCardView,
  MemoryQuery,
  MemoryResult,
  MemorySourceRef,
} from "@through-the-days/contracts";
import { toCommandError, useMemoryPort } from "../../api/client";
import { registerFlusher } from "../../state/flush";
import { useLeaveGuard } from "../../state/navigation";

/** Source freshness and intentional writes live independently of the quotation layout. */
export function useMemories(includeHidden: boolean) {
  const api = useMemoryPort();
  const [cards, setCards] = useState<MemoryCardView[] | null>(null);
  const [result, setResult] = useState<MemoryResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);
  const [changed, setChanged] = useState(false);
  const mounted = useRef(false),
    epoch = useRef(0),
    reads = useRef(0),
    pending = useRef(false);
  const writing = useRef<Promise<boolean> | null>(null);
  useLeaveGuard(() => writing.current === null);
  useEffect(
    () =>
      registerFlusher({
        hasPending: () => writing.current !== null,
        flush: () => writing.current,
      }),
    [],
  );
  const reload = useCallback(async () => {
    const version = ++reads.current,
      source = epoch.current;
    setLoading(true);
    try {
      const next = await api.getMemoryCards(includeHidden);
      if (
        mounted.current &&
        version === reads.current &&
        source === epoch.current
      )
        setCards(next);
    } catch (reason) {
      if (
        mounted.current &&
        version === reads.current &&
        source === epoch.current
      ) {
        setCards(null);
        setError(toCommandError(reason).message);
      }
    } finally {
      if (mounted.current && version === reads.current) setLoading(false);
    }
  }, [api, includeHidden]);
  useEffect(() => {
    mounted.current = true;
    void reload();
    const invalidate = () => {
      epoch.current++;
      reads.current++;
      setCards(null);
      setResult(null);
      setChanged(true);
      void reload();
    };
    window.addEventListener("journal-changed", invalidate);
    window.addEventListener("focus", invalidate);
    return () => {
      mounted.current = false;
      epoch.current++;
      reads.current++;
      window.removeEventListener("journal-changed", invalidate);
      window.removeEventListener("focus", invalidate);
    };
  }, [reload]);
  function run<T>(
    kind: "query" | "write",
    action: () => Promise<T>,
    apply?: (value: T) => void,
  ): Promise<boolean> {
    if (pending.current) return Promise.resolve(false);
    pending.current = true;
    setBusy(true);
    setError(null);
    const version = epoch.current;
    const task = Promise.resolve()
      .then(action)
      .then(async (value) => {
        if (mounted.current && version === epoch.current) apply?.(value);
        if (kind === "write" && mounted.current) await reload();
        return (
          mounted.current && (kind === "write" || version === epoch.current)
        );
      })
      .catch((reason) => {
        if (mounted.current) {
          setError(toCommandError(reason).message);
          if (
            ["conflict", "notFound", "memory"].includes(
              toCommandError(reason).code,
            )
          ) {
            epoch.current++;
            setResult(null);
            setCards(null);
            setChanged(true);
            void reload().catch(() => {});
          }
        }
        return false;
      })
      .finally(() => {
        pending.current = false;
        writing.current = null;
        if (mounted.current) setBusy(false);
      });
    if (kind === "write") writing.current = task;
    return task;
  }
  return {
    cards,
    result,
    error,
    busy,
    loading,
    changed,
    retryCards: () => {
      setError(null);
      void reload();
    },
    search: (query: MemoryQuery) =>
      run(
        "query",
        () => api.lookingBack(query),
        (next) => {
          setResult(next);
          setChanged(false);
        },
      ),
    pin: (id: string, title: string, source: MemorySourceRef) =>
      run("write", () => api.pinMemory(id, title, source)),
    update: (card: MemoryCardView, title: string, hidden: boolean) =>
      run("write", () =>
        api.updateMemoryCard(card.card.id, card.card.revision, title, hidden),
      ),
    remove: (card: MemoryCardView) =>
      run("write", () =>
        api.deleteMemoryCard(card.card.id, card.card.revision),
      ),
  };
}
