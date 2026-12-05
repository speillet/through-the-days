import { useState } from "react";
import { toCommandError, useDesktopPort } from "../../api/client";
import type { StartupStatus } from "../../api/types";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { useStartup } from "../../state/startup";
import { STILL_NOT_OPEN } from "./constants";
import { DataLocation, Recovery } from "./Recovery";

export function OpenFailure({ status }: { status: StartupStatus }) {
  const api = useDesktopPort();
  const { setStatus } = useStartup();
  const [busy, setBusy] = useState(false);
  const [retryNote, setRetryNote] = useState<{
    tone: "info" | "error";
    text: string;
  } | null>(null);

  async function retry() {
    if (busy) return;
    setBusy(true);
    setRetryNote(null);
    try {
      const next = await api.retryStartup();
      if (next.state === "failed") {
        setRetryNote({ tone: "info", text: STILL_NOT_OPEN });
      }
      setStatus(next);
    } catch (caught) {
      setRetryNote({ tone: "error", text: toCommandError(caught).message });
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <h1 className="startup__title">The journal could not be opened</h1>
      <Notice tone="error">
        {status.message ?? "Something went wrong while opening the journal."}
      </Notice>
      <DataLocation path={status.dataLocation} />
      <div className="startup__actions">
        <Button variant="primary" busy={busy} onClick={() => void retry()}>
          Try again
        </Button>
      </div>
      {retryNote ? (
        <Notice tone={retryNote.tone}>{retryNote.text}</Notice>
      ) : null}
      <Recovery status={status}>
        <p>
          If the journal file is damaged, restore your journal from a backup
          file. The journal that can’t be opened is kept aside in the app’s data
          folder; it is not deleted. You can also erase all app data on this Mac
          and start again with an empty journal.
        </p>
      </Recovery>
    </>
  );
}

export function Unsupported({ status }: { status: StartupStatus }) {
  return (
    <>
      <h1 className="startup__title">This journal can’t be opened</h1>
      <Notice tone="warning" politeness="off">
        {status.message ??
          "This journal was created by a newer version of Through the Days or is not a journal database. It has not been changed."}
      </Notice>
      <p>
        If a newer version of Through the Days made this journal, install that
        version to open it.
      </p>
      <DataLocation path={status.dataLocation} />
      <Recovery status={status}>
        <p>
          If the journal file is damaged or is not a Through the Days journal,
          you can restore your journal from a backup file instead. The file that
          can’t be opened is kept aside in the app’s data folder; it is not
          deleted. You can also erase all app data on this Mac and start again
          with an empty journal.
        </p>
      </Recovery>
    </>
  );
}
