import { invoke } from '@tauri-apps/api/core';

export interface FoundationStatus {
  version: string;
  elapsedMillis: number;
  smokeTest: boolean;
}

export async function readFoundation(): Promise<FoundationStatus> {
  const result = await invoke<FoundationStatus>('foundation_status');
  if (typeof result.version !== 'string' ||
      !Number.isSafeInteger(result.elapsedMillis) || result.elapsedMillis < 0 ||
      typeof result.smokeTest !== 'boolean') {
    throw new Error('Invalid native foundation response');
  }
  return result;
}

// Native code rejects this command outside an explicitly requested smoke run.
export async function confirmSmoke(version: string, report?: string): Promise<void> {
  await invoke('confirm_smoke', { version, report: report ?? null });
}
