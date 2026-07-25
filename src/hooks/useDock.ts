import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { dockSetExpanded, getDockState } from "../api/window";
import type { DockViewState } from "../types";

const COLLAPSE_DELAY_MS = 400;

const DEFAULT_DOCK_STATE: DockViewState = {
  mode: "normal",
  edge: null,
};

export function useDock() {
  const [dockState, setDockState] = useState<DockViewState>(DEFAULT_DOCK_STATE);
  const collapseTimer = useRef<number | null>(null);

  useEffect(() => {
    void getDockState().then(setDockState);

    const unlistenDock = listen<DockViewState>("dock-state-changed", (event) => {
      setDockState(event.payload);
    });

    return () => {
      void unlistenDock.then((unlisten) => unlisten());
    };
  }, []);

  const clearCollapseTimer = useCallback(() => {
    if (collapseTimer.current !== null) {
      window.clearTimeout(collapseTimer.current);
      collapseTimer.current = null;
    }
  }, []);

  const startDrag = useCallback(() => {
    clearCollapseTimer();
    void getCurrentWindow().startDragging();
  }, [clearCollapseTimer]);

  const expandDock = useCallback(() => {
    if (dockState.mode !== "docked") {
      return;
    }
    clearCollapseTimer();
    void dockSetExpanded(true).then(setDockState);
  }, [clearCollapseTimer, dockState.mode]);

  const collapseDock = useCallback(() => {
    if (dockState.mode !== "expanded") {
      return;
    }
    clearCollapseTimer();
    collapseTimer.current = window.setTimeout(() => {
      void dockSetExpanded(false).then(setDockState);
    }, COLLAPSE_DELAY_MS);
  }, [clearCollapseTimer, dockState.mode]);

  const cancelCollapse = useCallback(() => {
    clearCollapseTimer();
  }, [clearCollapseTimer]);

  return {
    dockState,
    startDrag,
    expandDock,
    collapseDock,
    cancelCollapse,
  };
}
