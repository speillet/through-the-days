import { useEffect, useState } from "react";
import { usePreservationPort } from "../../api/client";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { APP_NAME } from "../../domain/copy";
import { KEYCHAIN_PENDING_TEXT } from "../backup/status";
import { KEYCHAIN_HINT_DELAY_MS } from "./constants";

export function Opening() {
  const api = usePreservationPort();
  const [waitingForKeychain, setWaitingForKeychain] = useState(false);
  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      api.backupStatus().then(
        (backup) => {
          if (active) setWaitingForKeychain(backup.keychainPending);
        },
        () => {
          // Opening keeps waiting when no backup status is available yet.
        },
      );
    }, KEYCHAIN_HINT_DELAY_MS);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [api]);
  return (
    <>
      <h1 className="startup__title">{APP_NAME}</h1>
      <p role="status">Opening your journal…</p>
      {waitingForKeychain ? (
        <Notice tone="info">
          {KEYCHAIN_PENDING_TEXT} After you answer it, the app may take a few
          more seconds to back up and upgrade your journal.
        </Notice>
      ) : null}
    </>
  );
}

export function StatusUnavailable({
  message,
  onRetry,
}: {
  message: string;
  onRetry(): Promise<void>;
}) {
  const [busy, setBusy] = useState(false);
  return (
    <>
      <h1 className="startup__title">The journal could not be opened</h1>
      <Notice tone="error">{message}</Notice>
      <div className="startup__actions">
        <Button
          variant="primary"
          busy={busy}
          onClick={() => {
            setBusy(true);
            void onRetry().finally(() => setBusy(false));
          }}
        >
          Try again
        </Button>
      </div>
    </>
  );
}
