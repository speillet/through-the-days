import { useRef, useState } from "react";
import { toCommandError, useApiPort } from "../../../api/client";
import type { Milestone } from "../../../api/types";
import { Button } from "../../../components/Button";
import { Dialog } from "../../../components/Dialog";
import { TAB_STOP } from "../../../components/keyboard";
import { Notice } from "../../../components/Notice";

export function MilestoneDialog({
  milestone,
  onClose,
}: {
  milestone: Milestone;
  onClose: () => void;
}) {
  const api = useApiPort(["saveMilestone"]);
  const [value, setValue] = useState(milestone);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const titleField = useRef<HTMLInputElement>(null);

  async function save() {
    if (!value.title.trim()) {
      setError("Add a title before saving this milestone.");
      titleField.current?.focus();
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await api.saveMilestone(value);
      onClose();
    } catch (caught) {
      setError(toCommandError(caught).message);
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      open
      title={milestone.revision ? "Edit milestone" : "Add milestone"}
      onClose={() => {
        if (!busy) onClose();
      }}
      footer={
        <>
          <Button onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button variant="primary" busy={busy} onClick={() => void save()}>
            Save milestone
          </Button>
        </>
      }
    >
      <div className="milestone-form">
        <label className="reading-field">
          Date
          <input
            tabIndex={TAB_STOP}
            type="date"
            lang="en-GB"
            value={value.date}
            onChange={(event) =>
              setValue({ ...value, date: event.target.value })
            }
          />
        </label>
        <label className="reading-field">
          Title
          <input
            ref={titleField}
            tabIndex={TAB_STOP}
            value={value.title}
            onChange={(event) =>
              setValue({ ...value, title: event.target.value })
            }
          />
        </label>
        <label className="reading-field">
          Notes
          <textarea
            tabIndex={TAB_STOP}
            rows={4}
            value={value.notes}
            onChange={(event) =>
              setValue({ ...value, notes: event.target.value })
            }
          />
        </label>
      </div>
      {error ? <Notice tone="error">{error}</Notice> : null}
    </Dialog>
  );
}
