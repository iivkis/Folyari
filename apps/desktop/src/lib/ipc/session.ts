import { invoke } from '@tauri-apps/api/core';

export async function initializeSession(operatorId: string, accessKey: string): Promise<boolean> {
  const result = await invoke<unknown>('initialize_session', { operatorId, accessKey });
  if (typeof result !== 'boolean') throw new Error('Invalid session response');
  return result;
}
export async function sessionActive(): Promise<boolean> {
  const result = await invoke<unknown>('session_active');
  if (typeof result !== 'boolean') throw new Error('Invalid session response');
  return result;
}
export async function endSession(): Promise<void> { await invoke('end_session'); }
export async function closeApp(): Promise<void> { await invoke('close_app'); }
