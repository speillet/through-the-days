import type { DesktopLifecyclePort } from "../ports/desktop";
import type { StartupStatus } from "../types";

export interface MemoryDesktopContext {
  startupStatus(): StartupStatus;
  retryStartup(): StartupStatus;
  today(): string;
  eraseAppData(confirmation: string): StartupStatus;
}

export function createMemoryDesktopAdapter(
  context: MemoryDesktopContext,
): DesktopLifecyclePort {
  return {
    async startupStatus() {
      return context.startupStatus();
    },
    async retryStartup() {
      return context.retryStartup();
    },
    async today() {
      return context.today();
    },
    async eraseAppData(confirmation) {
      return context.eraseAppData(confirmation);
    },
    onFlushRequest() {
      return () => {};
    },
    async confirmExit() {},
    async cancelExit() {},
  };
}
