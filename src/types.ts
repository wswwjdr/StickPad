export interface Note {
  id: number;
  content: string;
  is_sensitive: boolean;
  remark: string;
  group_id: number | null;
}

export interface Group {
  id: number;
  name: string;
}

/** 列表过滤：全部、未分组，或指定分组 id */
export type GroupFilter = "all" | "ungrouped" | number;

/** 传给后端排序命令的过滤参数 */
export type MoveGroupFilter = number | "ungrouped" | null;

export type SnapEdge = "top" | "left" | "right";

export type DockMode = "normal" | "docked" | "expanded";

export type Theme = "paper" | "raycast";

export interface DockViewState {
  mode: DockMode;
  edge: SnapEdge | null;
}

export interface AppConfig {
  max_items: number;
  window_width: number;
  window_height: number;
  window_opacity: number;
  dock_opacity: number;
  theme: Theme;
}

export interface SaveSettingsInput {
  max_items: number;
  window_width: number;
  window_height: number;
  window_opacity: number;
  dock_opacity: number;
  theme: Theme;
}
