import { listen } from "@tauri-apps/api/event";
import type { DesktopLifecyclePort } from "../ports/desktop";
import type { StartupStatus } from "../types";
import { call } from "./shared";

export const FLUSH_REQUEST_EVENT = "app://flush-request";

export function createDesktopAdapter(): DesktopLifecyclePort {
  return {
    startupStatus: () => call<StartupStatus>("startup_status"),
    retryStartup: () => call<StartupStatus>("retry_startup"),
    today: () => call<string>("today"),
    eraseAppData: (confirmation) =>
      call<StartupStatus>("erase_app_data", { confirmation }),
    onFlushRequest(callback) {
      let unlisten: (() => void) | null = null;
      let cancelled = false;
      listen(FLUSH_REQUEST_EVENT, () => {
        Promise.resolve()
          .then(callback)
          .catch(() => {
            // Keep the journal open when a save or flush listener fails.
          });
      }).then(
        (stop) => {
          if (cancelled) stop();
          else unlisten = stop;
        },
        () => {
          // A missing listener must not turn a failed save into a forced quit.
        },
      );
      return () => {
        cancelled = true;
        unlisten?.();
      };
    },
    confirmExit: async () => {
      await call<null>("confirm_exit");
    },
    cancelExit: async () => {
      await call<null>("cancel_exit");
    },
  };
}
