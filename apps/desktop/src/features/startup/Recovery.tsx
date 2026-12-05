import { useState, type ReactNode } from "react";
import { toCommandError, useApiPort } from "../../api/client";
import type { RestoreOutcome, StartupStatus } from "../../api/types";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { useStartup } from "../../state/startup";
import {
  RestoreDialog,
  restoredNotice,
  type RestoreTarget,
} from "../backup/RestoreDialog";
import { EraseDialog } from "../settings/EraseSection";

export function DataLocation({ path }: { path: string }) {
  return (
    <p>
      Your journal is kept in: <span className="startup__path">{path}</span>
    </p>
  );
}

export function Recovery({
  status,
  children,
}: {
  status: StartupStatus;
  children: ReactNode;
}) {
  const api = useApiPort(["chooseRestoreFile", "startupStatus"]);
  const { setStatus } = useStartup();
  const [picking, setPicking] = useState(false);
  const [pickError, setPickError] = useState<string | null>(null);
  const [target, setTarget] = useState<RestoreTarget | null>(null);
  const [eraseOpen, setEraseOpen] = useState(false);

  async function chooseFile() {
    if (picking) return;
    setPicking(true);
    setPickError(null);
    try {
      const picked = await api.chooseRestoreFile();
      if (picked) {
        setTarget({
          source: { kind: "picked" },
          label: `Backup file: ${picked.name}`,
        });
      }
    } catch (caught) {
      setPickError(toCommandError(caught).message);
    } finally {
      setPicking(false);
    }
  }

  async function restored(outcome: RestoreOutcome) {
    setTarget(null);
    let next: StartupStatus;
    try {
      next = await api.startupStatus();
    } catch {
      next = { ...status, state: "ready", fromVersion: null, message: null };
    }
    setStatus(next, restoredNotice(outcome));
  }

  return (
    <div className="startup__step startup__recovery">
      <h2 className="startup__step-title">Get your journal back</h2>
      {children}
      <div className="startup__actions">
        <Button busy={picking} onClick={() => void chooseFile()}>
          Restore from a backup file…
        </Button>
        <Button variant="danger" onClick={() => setEraseOpen(true)}>
          Erase app data…
        </Button>
      </div>
      {pickError ? <Notice tone="error">{pickError}</Notice> : null}
      <RestoreDialog
        target={target}
        status={null}
        context="startup"
        onClose={() => setTarget(null)}
        onRestored={(outcome) => void restored(outcome)}
      />
      <EraseDialog
        open={eraseOpen}
        onClose={() => setEraseOpen(false)}
        onErased={(next, notice, tone) => {
          setEraseOpen(false);
          setStatus(next, notice, tone);
        }}
      />
    </div>
  );
}
