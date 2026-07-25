import { invoke } from "@tauri-apps/api/core";
import type { AppConfig, SaveSettingsInput, Theme } from "../types";

type AppConfigRaw = AppConfig & {
  maxItems?: number;
  windowWidth?: number;
  windowHeight?: number;
  windowOpacity?: number;
  dockOpacity?: number;
  theme?: Theme;
};

export function normalizeAppConfig(raw: AppConfigRaw): AppConfig {
  return {
    max_items: raw.max_items ?? raw.maxItems ?? 20,
    window_width: raw.window_width ?? raw.windowWidth ?? 360,
    window_height: raw.window_height ?? raw.windowHeight ?? 480,
    window_opacity: raw.window_opacity ?? raw.windowOpacity ?? 0.92,
    dock_opacity: raw.dock_opacity ?? raw.dockOpacity ?? 0.55,
    theme: raw.theme ?? "paper",
  };
}

export async function getConfig(): Promise<AppConfig> {
  const raw = await invoke<AppConfigRaw>("get_config");
  return normalizeAppConfig(raw);
}

export async function saveSettings(input: SaveSettingsInput): Promise<AppConfig> {
  const raw = await invoke<AppConfigRaw>("save_settings", {
    windowWidth: input.window_width,
    windowHeight: input.window_height,
    windowOpacity: input.window_opacity,
    dockOpacity: input.dock_opacity,
    maxItems: input.max_items,
    theme: input.theme,
  });
  return normalizeAppConfig(raw);
}

export async function resetSettings(): Promise<AppConfig> {
  const raw = await invoke<AppConfigRaw>("reset_settings");
  return normalizeAppConfig(raw);
}

export const DEFAULT_SETTINGS: SaveSettingsInput = {
  max_items: 20,
  window_width: 360,
  window_height: 480,
  window_opacity: 0.92,
  dock_opacity: 0.55,
  theme: "paper",
};
