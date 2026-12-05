import { invoke } from "@tauri-apps/api/core";
import type { CommandError } from "../types";
import { isCommandError, toCommandError } from "../errors";

export type InvokeCall = <T>(
  command: string,
  args?: Record<string, unknown>,
  fallback?: CommandError,
) => Promise<T>;

export const ENTRY_NOT_SENT: Readonly<CommandError> = Object.freeze({
  code: "document",
  message:
    "The entry could not be sent to the journal. Undo your last change and try again.",
});

export async function call<T>(
  command: string,
  args?: Record<string, unknown>,
  fallback?: CommandError,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (fallback && !isCommandError(error)) throw { ...fallback };
    throw toCommandError(error);
  }
}
