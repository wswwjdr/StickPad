import { invoke } from "@tauri-apps/api/core";
import type { DockViewState } from "../types";

export async function hideToTray(): Promise<void> {
  return invoke("hide_to_tray");
}

export async function getDockState(): Promise<DockViewState> {
  return invoke<DockViewState>("get_dock_state");
}

export async function finishWindowDrag(): Promise<DockViewState> {
  return invoke<DockViewState>("finish_window_drag");
}

export async function dockSetExpanded(expanded: boolean): Promise<DockViewState> {
  return invoke<DockViewState>("dock_set_expanded", { expanded });
}
