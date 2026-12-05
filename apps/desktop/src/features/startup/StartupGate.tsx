import type { ReactNode } from "react";
import { useStartup } from "../../state/startup";
import { OpenFailure, Unsupported } from "./Failure";
import { Opening, StatusUnavailable } from "./Opening";
import { ProtectedUpgrade } from "./ProtectedUpgrade";
import "./startup.css";

export {
  KEYCHAIN_HINT_DELAY_MS,
  STILL_NOT_OPEN,
  UPGRADED_NOTICE,
} from "./constants";

/** Status-to-workflow router while the journal is unavailable. */
export function StartupGate() {
  const { status, error, refresh } = useStartup();
  let content: ReactNode;
  if (error) {
    content = <StatusUnavailable message={error.message} onRetry={refresh} />;
  } else if (!status) {
    content = <Opening />;
  } else if (status.state === "needsMigration") {
    content = <ProtectedUpgrade status={status} />;
  } else if (status.state === "unsupported") {
    content = <Unsupported status={status} />;
  } else {
    content = <OpenFailure status={status} />;
  }
  return (
    <main className="startup-gate">
      <div className="startup panel">{content}</div>
    </main>
  );
}
