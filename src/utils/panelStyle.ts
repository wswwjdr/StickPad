import type { CSSProperties } from "react";

export function buildPanelStyle(displayOpacity: number): CSSProperties {
  return {
    backgroundColor: displayOpacity <= 0 ? "transparent" : "var(--paper)",
    borderColor: "var(--line-strong)",
  };
}
