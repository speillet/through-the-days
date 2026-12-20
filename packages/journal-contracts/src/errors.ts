// Framework-free validation and normalization of the native command error contract.
import type { CommandError, ErrorCode } from './types';

const ERROR_CODES: ReadonlySet<string> = new Set<ErrorCode>([
  'cbt',
  'goal',
  'semantic',
  'memory',
  'question',
  'storage',
  'conflict',
  'occupied',
  'notFound',
  'date',
  'document',
  'migrationRequired',
  'unsupported',
  'score',
  'completion',
  'reflection',
  'emotion',
  'backup',
  'backupValidation',
  'restore',
  'passphrase',
  'damaged',
  'backupRegistry',
  'backupFolder',
  'backupUnavailable',
  'safetyBackupFailed',
  'notReady',
  'needsFolder',
  'needsPassphrase',
  'keychain',
  'confirmation',
  'aiKeyFormat',
  'aiKeychain',
  'aiModel',
  'aiNoKey',
  'aiNotReady',
  'aiUnavailable',
  'aiKeyRejected',
  'aiRequestFailed',
  'aiRepeated',
  'aiRefused',
  'aiInvalidOutput',
  'aiCancelled',
  'aiTimedOut',
  'aiModelUnavailable',
  'aiTooLong',
  'unknown',
]);

export const UNKNOWN_ERROR_MESSAGE = 'Something went wrong. Please try again.';

export function isCommandError(value: unknown): value is CommandError {
  if (typeof value !== 'object' || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.code === 'string' &&
    ERROR_CODES.has(candidate.code) &&
    typeof candidate.message === 'string' &&
    candidate.message.trim() !== ''
  );
}

/**
 * Normalises anything a command can reject with. Native command errors keep their
 * code and English message; anything else (an invoke failure, a programming error)
 * becomes a generic English message so internal details never reach the interface.
 */
export function toCommandError(error: unknown): CommandError {
  if (isCommandError(error)) return { code: error.code, message: error.message };
  return { code: 'unknown', message: UNKNOWN_ERROR_MESSAGE };
}
