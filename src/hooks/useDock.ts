import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { dockSetExpanded, getDockState, setImeComposing } from "../api/window";
import type { DockViewState } from "../types";

const COLLAPSE_DELAY_MS = 400;

const DEFAULT_DOCK_STATE: DockViewState = {
  mode: "normal",
  edge: null,
};

/**
 * 订阅吸附状态，并提供展开 / 延迟收回 / 拖动入口。
 *
 * 拼音输入法候选框是独立系统窗口：会触发面板 mouseleave，也会让宿主收到伪 Moved。
 * 本钩子在组字期间取消收回，并把组字状态同步给宿主，避免误收起或误吸附。
 *
 * @returns dockState 当前吸附视图状态；startDrag / expandDock / collapseDock / cancelCollapse 交互回调
 */
export function useDock() {
  const [dockState, setDockState] = useState<DockViewState>(DEFAULT_DOCK_STATE);
  const collapseTimer = useRef<number | null>(null);
  const composingRef = useRef(false);

  useEffect(() => {
    void getDockState().then(setDockState);

    const unlistenDock = listen<DockViewState>("dock-state-changed", (event) => {
      setDockState(event.payload);
    });

    return () => {
      void unlistenDock.then((unlisten) => unlisten());
    };
  }, []);

  /**
   * 清除尚未触发的贴边收回定时器。
   *
   * @returns 无返回值
   */
  const clearCollapseTimer = useCallback(() => {
    if (collapseTimer.current !== null) {
      window.clearTimeout(collapseTimer.current);
      collapseTimer.current = null;
    }
  }, []);

  useEffect(() => {
    /**
     * 组字开始：取消收回，并通知宿主忽略本次伪移动。
     *
     * @returns 无返回值
     */
    const onCompositionStart = () => {
      composingRef.current = true;
      clearCollapseTimer();
      void setImeComposing(true);
    };

    /**
     * 组字结束或取消：允许后续真正的鼠标离开去收回窗口。
     *
     * @returns 无返回值
     */
    const onCompositionEnd = () => {
      composingRef.current = false;
      void setImeComposing(false);
    };

    document.addEventListener("compositionstart", onCompositionStart);
    document.addEventListener("compositionend", onCompositionEnd);
    document.addEventListener("compositioncancel", onCompositionEnd);

    return () => {
      document.removeEventListener("compositionstart", onCompositionStart);
      document.removeEventListener("compositionend", onCompositionEnd);
      document.removeEventListener("compositioncancel", onCompositionEnd);
      composingRef.current = false;
      void setImeComposing(false);
    };
  }, [clearCollapseTimer]);

  /**
   * 取消收回并开始原生拖动，用于标题栏与贴边图标。
   *
   * @returns 无返回值
   */
  const startDrag = useCallback(() => {
    clearCollapseTimer();
    void getCurrentWindow().startDragging();
  }, [clearCollapseTimer]);

  /**
   * 从贴边图标展开为完整面板。
   *
   * @returns 无返回值；非 docked 时直接返回
   */
  const expandDock = useCallback(() => {
    if (dockState.mode !== "docked") {
      return;
    }
    clearCollapseTimer();
    void dockSetExpanded(true).then(setDockState);
  }, [clearCollapseTimer, dockState.mode]);

  /**
   * 鼠标离开展开面板后延迟收回为图标。组字期间不启动定时器，避免候选框误触发收起。
   *
   * @returns 无返回值；非 expanded 或正在组字时直接返回
   */
  const collapseDock = useCallback(() => {
    if (dockState.mode !== "expanded") {
      return;
    }
    if (composingRef.current) {
      return;
    }
    clearCollapseTimer();
    collapseTimer.current = window.setTimeout(() => {
      if (composingRef.current) {
        collapseTimer.current = null;
        return;
      }
      void dockSetExpanded(false).then(setDockState);
    }, COLLAPSE_DELAY_MS);
  }, [clearCollapseTimer, dockState.mode]);

  /**
   * 鼠标回到面板时取消尚未执行的收回。
   *
   * @returns 无返回值
   */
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
