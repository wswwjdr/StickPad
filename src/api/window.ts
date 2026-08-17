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

/**
 * 把当前是否处于 IME 组字同步给宿主，避免候选框引起的伪 Moved 触发吸附。
 *
 * @param composing 是否正在拼音/组字
 * @returns 无返回值；宿主命令失败时 Promise 拒绝
 */
export async function setImeComposing(composing: boolean): Promise<void> {
  return invoke("set_ime_composing", { composing });
}
