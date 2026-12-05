import type { StartupStatus } from "../types";

/** Native lifecycle operations, isolated from journal and provider business logic. */
export interface DesktopLifecyclePort {
  startupStatus(): Promise<StartupStatus>;
  retryStartup(): Promise<StartupStatus>;
  today(): Promise<string>;
  eraseAppData(confirmation: string): Promise<StartupStatus>;
  onFlushRequest(callback: () => void | Promise<void>): () => void;
  confirmExit(): Promise<void>;
  cancelExit(): Promise<void>;
}
