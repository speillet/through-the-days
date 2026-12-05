import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { toCommandError, usePreservationPort } from "../../api/client";
import type { BackupStatus, StartupStatus } from "../../api/types";
import { Button } from "../../components/Button";
import { Notice } from "../../components/Notice";
import { useStartup } from "../../state/startup";
import {
  EMPTY_PASSPHRASE,
  focusFirstProblem,
  PassphraseFields,
  PassphraseGuidance,
  type PassphraseValues,
} from "../backup/PassphraseFields";
import {
  hasProblems,
  newPassphraseProblems,
  type PassphraseProblems,
} from "../backup/status";
import { NOT_CHANGED, UPGRADED_NOTICE } from "./constants";
import { DataLocation, Recovery } from "./Recovery";

export function ProtectedUpgrade({ status }: { status: StartupStatus }) {
  const api = usePreservationPort();
  const { setStatus } = useStartup();
  const formId = useId();
  const passphraseRef = useRef<HTMLInputElement>(null);
  const confirmationRef = useRef<HTMLInputElement>(null);
  const [backup, setBackup] = useState<BackupStatus | null>(null);
  const [values, setValues] = useState<PassphraseValues>(EMPTY_PASSPHRASE);
  const [problems, setProblems] = useState<PassphraseProblems>({});
  const [folderError, setFolderError] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attemptFailed, setAttemptFailed] = useState(false);
  const [busy, setBusy] = useState<"folder" | "upgrade" | "session" | null>(
    null,
  );

  useEffect(() => {
    let active = true;
    api.backupStatus().then(
      (next) => {
        if (!active) return;
        setBackup(next);
        setValues((current) => ({ ...current, remember: next.remembered }));
      },
      () => {
        // The folder step remains available without a backup status.
      },
    );
    return () => {
      active = false;
    };
  }, [api]);

  const folderChosen = Boolean(backup?.folderPath);
  const sessionPassphrase = Boolean(backup?.passphraseAvailable);

  async function chooseFolder() {
    if (busy) return;
    setBusy("folder");
    setFolderError(null);
    try {
      setBackup(await api.chooseBackupFolder());
    } catch (caught) {
      setFolderError(toCommandError(caught).message);
    } finally {
      setBusy(null);
    }
  }

  async function migrate(
    kind: "upgrade" | "session",
    passphrase: string | null,
    remember: boolean,
  ) {
    setBusy(kind);
    try {
      const next = await api.migrateJournal(passphrase, remember);
      setValues(EMPTY_PASSPHRASE);
      setStatus(next, next.state === "ready" ? UPGRADED_NOTICE : undefined);
    } catch (caught) {
      setError(`${toCommandError(caught).message} ${NOT_CHANGED}`);
      setAttemptFailed(true);
      setBusy(null);
    }
  }

  async function upgrade(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    setError(null);
    if (!folderChosen) {
      setFolderError("Choose a backup folder first.");
      return;
    }
    const found = newPassphraseProblems(values.passphrase, values.confirmation);
    setProblems(found);
    if (hasProblems(found)) {
      focusFirstProblem(found, passphraseRef, confirmationRef);
      return;
    }
    await migrate("upgrade", values.passphrase, values.remember);
  }

  async function upgradeWithSessionPassphrase() {
    if (busy) return;
    setError(null);
    if (!folderChosen) {
      setFolderError("Choose a backup folder first.");
      return;
    }
    await migrate("session", null, backup?.remembered ?? false);
  }

  return (
    <>
      <h1 className="startup__title">Protect your journal before upgrading</h1>
      <p>
        This version of Through the Days stores journals in a newer format.
        Before your journal is upgraded, the app makes an encrypted backup of
        it, so you can return to it if anything goes wrong. Nothing has been
        changed yet.
      </p>
      <p>
        Older versions cannot open the upgraded journal. To return to an older
        version, keep the newer journal aside and use that older version to
        restore the pre-upgrade backup. Restoring with this version keeps the
        newer format.
      </p>
      {status.message ? (
        <Notice tone="warning" title="The automatic upgrade could not run">
          {status.message}
        </Notice>
      ) : null}

      <form
        id={formId}
        className="startup__form"
        noValidate
        onSubmit={(event) => void upgrade(event)}
      >
        <div className="startup__step">
          <h2 className="startup__step-title">1. Backup folder</h2>
          {folderChosen && backup ? (
            <p>
              The backup will be saved in {backup.folderName}{" "}
              <span className="startup__path">{backup.folderPath}</span>
            </p>
          ) : (
            <p>
              Choose a folder on this Mac or on an external drive for encrypted
              backups.
            </p>
          )}
          <div className="startup__actions">
            <Button
              busy={busy === "folder"}
              onClick={() => void chooseFolder()}
            >
              {folderChosen ? "Change folder…" : "Choose backup folder…"}
            </Button>
          </div>
          {folderError ? <Notice tone="error">{folderError}</Notice> : null}
        </div>

        <div className="startup__step">
          <h2 className="startup__step-title">2. Backup passphrase</h2>
          {sessionPassphrase ? (
            <>
              <p>
                {backup?.remembered
                  ? "Your backup passphrase is remembered in macOS Keychain. You can back up and upgrade with it, or enter a different passphrase below."
                  : "Your backup passphrase was entered in this session. You can back up and upgrade with it, or enter a different passphrase below."}
              </p>
              <div className="startup__actions">
                <Button
                  variant="primary"
                  busy={busy === "session"}
                  onClick={() => void upgradeWithSessionPassphrase()}
                >
                  Back up and upgrade with this passphrase
                </Button>
              </div>
            </>
          ) : null}
          <PassphraseGuidance />
          <PassphraseFields
            values={values}
            onChange={setValues}
            problems={problems}
            passphraseRef={passphraseRef}
            confirmationRef={confirmationRef}
          />
        </div>

        {busy === "upgrade" || busy === "session" ? (
          <Notice tone="info">
            Backing up and upgrading your journal. This can take a few seconds…
          </Notice>
        ) : null}
        {error ? (
          <Notice tone="error" title="The journal was not upgraded">
            {error}
          </Notice>
        ) : null}
        <div className="startup__actions">
          <Button
            variant={sessionPassphrase ? "secondary" : "primary"}
            type="submit"
            busy={busy === "upgrade"}
          >
            Back up and upgrade
          </Button>
        </div>
      </form>

      {attemptFailed || status.message ? (
        <>
          <DataLocation path={status.dataLocation} />
          <Recovery status={status}>
            <p>
              If the upgrade keeps failing, for example because the journal file
              is damaged, you can restore your journal from a backup file
              instead. The journal that can’t be upgraded is kept aside in the
              app’s data folder; it is not deleted. You can also erase all app
              data on this Mac and start again with an empty journal.
            </p>
          </Recovery>
        </>
      ) : null}
    </>
  );
}
