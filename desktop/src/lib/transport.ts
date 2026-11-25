// Desktop transport (Tauri). Swapped for src/web/transport.ts by vite.web.config.ts in web builds.
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export const isWeb = false;
export { invoke };

export const photoUrl = (name: string) => convertFileSrc(name, 'photo');
export const loadPhotoUrl = async (name: string) => convertFileSrc(name, 'photo');

export const setWindowTheme = (theme: 'light' | 'dark' | null) =>
  Promise.resolve().then(() => getCurrentWindow().setTheme(theme)).catch(() => {});
