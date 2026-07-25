export interface Note {
  id: number;
  content: string;
  is_sensitive: boolean;
  remark: string;
}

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
