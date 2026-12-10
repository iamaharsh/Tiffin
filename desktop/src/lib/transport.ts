// Desktop transport (Tauri). Swapped for src/web/transport.ts by vite.web.config.ts in web builds.
import { invoke as tauriInvoke, convertFileSrc, type InvokeArgs, type InvokeOptions } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export const isWeb = false;
/** the phone app: the same shell, without the desktop-only parts (inbox, updater, shared-folder sync) */
export const isMobile = /Android|iPhone|iPad/i.test(navigator.userAgent);

// Tauri can't read a request body on Android, so picture bytes go there as base64 in JSON, with the header values
// beside it (read back by `picture` and `picture_header` in src-tauri/src/lib.rs).
const android = /Android/i.test(navigator.userAgent);
export const invoke = async <T>(cmd: string, args?: InvokeArgs, options?: InvokeOptions): Promise<T> =>
  android && args instanceof Uint8Array
    ? tauriInvoke<T>(cmd, { ...Object.fromEntries(new Headers(options?.headers)), base64: await base64Of(args) })
    : tauriInvoke<T>(cmd, args, options);

const base64Of = (bytes: Uint8Array) =>
  new Promise<string>((ok, fail) => {
    const reader = new FileReader();
    reader.onload = () => ok(String(reader.result).slice(String(reader.result).indexOf(',') + 1));
    reader.onerror = () => fail(reader.error);
    reader.readAsDataURL(new Blob([bytes as Uint8Array<ArrayBuffer>]));
  });

export type StorageStatus = { persisted: boolean | null; lastBackupAt: number | null };
export type InstallOutcome = 'installed' | 'cancelled' | 'unavailable' | 'error';
export const storageStatus = async (): Promise<StorageStatus> => ({ persisted: true, lastBackupAt: null });
export const requestPersistentStorage = async (): Promise<boolean> => true;
export const subscribeInstall = (fn: (available: boolean) => void): (() => void) => {
  fn(false);
  return () => {};
};
export const triggerInstall = async (): Promise<InstallOutcome> => 'unavailable';

export const photoUrl = (name: string) => convertFileSrc(name, 'photo');
export const loadPhotoUrl = async (name: string) => convertFileSrc(name, 'photo');

export const setWindowTheme = (theme: 'light' | 'dark' | null) =>
  Promise.resolve().then(() => getCurrentWindow().setTheme(theme)).catch(() => {});
