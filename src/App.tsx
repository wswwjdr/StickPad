import { motion } from "framer-motion";
import { useEffect, useMemo, useState } from "react";
import { hideToTray } from "./api/window";
import { DockIcon } from "./components/DockIcon";
import { GroupTabs } from "./components/GroupTabs";
import { InputBar } from "./components/InputBar";
import { NoteList } from "./components/NoteList";
import { SettingsPage } from "./components/SettingsPage";
import { useAppConfig } from "./hooks/useAppConfig";
import { useDock } from "./hooks/useDock";
import { useGroups } from "./hooks/useGroups";
import { useNotes } from "./hooks/useNotes";
import type { GroupFilter } from "./types";
import { buildPanelStyle } from "./utils/panelStyle";

type View = "notes" | "settings";

export default function App() {
  const [view, setView] = useState<View>("notes");
  const [hintOpen, setHintOpen] = useState(false);
  const [previewOpacity, setPreviewOpacity] = useState<number | null>(null);
  const [previewDockOpacity, setPreviewDockOpacity] = useState<number | null>(null);
  const [activeFilter, setActiveFilter] = useState<GroupFilter>("all");
  const [batchMode, setBatchMode] = useState(false);
  const [selectedIds, setSelectedIds] = useState<Set<number>>(() => new Set());
  const [batchSaving, setBatchSaving] = useState(false);
  const { config, save, reset, reload } = useAppConfig();
  const { notes, loading, error, create, update, setGroup, remove, moveUp, moveDown, moveTo, refresh } =
    useNotes();
  const {
    groups,
    error: groupError,
    refresh: refreshGroups,
    create: createGroup,
    rename: renameGroup,
    remove: removeGroup,
  } = useGroups();
  const { dockState, startDrag, expandDock, collapseDock, cancelCollapse } = useDock();

  /**
   * 将窗口隐藏至系统托盘。
   */
  const minimizeWindow = () => {
    void hideToTray();
  };

  /**
   * 退出批量模式并丢弃当前筛选范围内的选择。
   */
  const exitBatchMode = () => {
    setBatchMode(false);
    setSelectedIds(new Set());
  };

  /**
   * 切换当前筛选范围内单条便贴的选中状态。
   */
  const toggleSelected = (id: number) => {
    setSelectedIds((previous) => {
      const next = new Set(previous);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  /**
   * 选择或取消选择当前 Tab 中全部可见便贴。
   */
  const toggleSelectAll = () => {
    setSelectedIds((previous) => {
      if (filteredNotes.length > 0 && filteredNotes.every((note) => previous.has(note.id))) {
        return new Set();
      }
      return new Set(filteredNotes.map((note) => note.id));
    });
  };

  /**
   * 将当前选择原子地设置到目标分组；`null` 表示未分组。
   */
  const applyBatchGroup = async (groupId: number | null) => {
    if (selectedIds.size === 0 || batchSaving) {
      return;
    }
    setBatchSaving(true);
    try {
      await setGroup([...selectedIds], groupId);
      exitBatchMode();
    } finally {
      setBatchSaving(false);
    }
  };

  const openSettings = () => {
    setPreviewOpacity(null);
    setPreviewDockOpacity(null);
    setView("settings");
  };

  const closeSettings = () => {
    setPreviewOpacity(null);
    setPreviewDockOpacity(null);
    setView("notes");
  };

  const isSettings = view === "settings";
  const isDocked = dockState.mode === "docked";
  const isDockExpanded = dockState.mode === "expanded";
  const displayOpacity = isDocked
    ? (previewDockOpacity ?? config.dock_opacity)
    : (previewOpacity ?? config.window_opacity);
  const panelStyle = buildPanelStyle(displayOpacity);

  useEffect(() => {
    document.documentElement.dataset.theme = config.theme;
  }, [config.theme]);

  // 当前选中分组被删除后，回退到「全部」
  useEffect(() => {
    if (activeFilter === "all" || activeFilter === "ungrouped") {
      return;
    }
    if (!groups.some((g) => g.id === activeFilter)) {
      setActiveFilter("all");
      exitBatchMode();
    }
  }, [groups, activeFilter]);

  const filteredNotes = useMemo(() => {
    if (activeFilter === "all") {
      return notes;
    }
    if (activeFilter === "ungrouped") {
      return notes.filter((n) => n.group_id === null);
    }
    return notes.filter((n) => n.group_id === activeFilter);
  }, [notes, activeFilter]);

  const groupFilterParam =
    activeFilter === "all"
      ? null
      : activeFilter === "ungrouped"
        ? "ungrouped"
        : activeFilter;
  const panelError = error ?? groupError;

  /**
   * 导入会刷新全部数据，因此同时退出批量模式以避免保留失效 ID。
   */
  const handleImported = async () => {
    await refresh();
    await refreshGroups();
    await reload();
    exitBatchMode();
  };

  /**
   * 切换分组 Tab 时清空选择，确保批量操作严格限于当前可见范围。
   */
  const handleSelectFilter = (filter: GroupFilter) => {
    setActiveFilter(filter);
    setSelectedIds(new Set());
  };

  const handleSaveSettings = async (input: Parameters<typeof save>[0]) => {
    const updated = await save(input);
    await refresh();
    return updated;
  };

  const handleResetSettings = async () => {
    const updated = await reset();
    await refresh();
    return updated;
  };

  const toggleTheme = async () => {
    await save({
      ...config,
      theme: config.theme === "paper" ? "raycast" : "paper",
    });
  };

  const handleCreateNote = async (content: string, remark: string) => {
    const groupId =
      activeFilter === "all" || activeFilter === "ungrouped" ? null : activeFilter;
    await create(content, remark, groupId);
  };

  const handleRenameGroup = async (id: number, name: string) => {
    await renameGroup(id, name);
  };

  const handleDeleteGroup = async (id: number) => {
    await removeGroup(id);
    await refresh();
  };

  if (isDocked) {
    return (
      <motion.div
        className="dock-shell"
        initial={{ opacity: 0, scale: 0.9 }}
        animate={{ opacity: displayOpacity, scale: 1 }}
        transition={{ duration: 0.15, ease: [0.22, 1, 0.36, 1] }}
      >
        <DockIcon
          edge={dockState.edge}
          onMouseEnter={expandDock}
          onMouseDown={startDrag}
        />
      </motion.div>
    );
  }

  const panelEdgeClass = isDockExpanded && dockState.edge ? ` panel--dock-${dockState.edge}` : "";

  return (
    <motion.div
      className={`panel${panelEdgeClass}`}
      style={panelStyle}
      initial={{ opacity: 0, scale: 0.98 }}
      animate={{ opacity: displayOpacity, scale: 1 }}
      transition={{ duration: 0.15, ease: [0.22, 1, 0.36, 1] }}
      onMouseEnter={isDockExpanded ? cancelCollapse : undefined}
      onMouseLeave={isDockExpanded ? collapseDock : undefined}
    >
      <div className="panel__header">
        <div
          className="panel__drag"
          data-tauri-drag-region
          onMouseDown={startDrag}
        >
          <span className="panel__title">{isSettings ? "设置" : "StickPad"}</span>
        </div>
        <div className="panel__actions">
          <button
            type="button"
            className="panel__window-btn"
            aria-label="最小化"
            onClick={minimizeWindow}
          >
            <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
              <path d="M3.5 8h9" />
            </svg>
          </button>
          {isSettings ? (
            <button type="button" className="panel__back" onClick={closeSettings}>
              <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
                <path d="m9 3-5 5 5 5M4.5 8H13" />
              </svg>
              返回
            </button>
          ) : batchMode ? (
            <>
              <button
                type="button"
                className="panel__batch-action"
                onClick={toggleSelectAll}
                disabled={loading || filteredNotes.length === 0}
              >
                {selectedIds.size === filteredNotes.length && filteredNotes.length > 0
                  ? "取消全选"
                  : "全选"}
              </button>
              <select
                className="panel__batch-select"
                value=""
                disabled={selectedIds.size === 0 || batchSaving}
                aria-label="设置所选便贴的分组"
                onChange={(event) => {
                  const value = event.target.value;
                  if (!value) {
                    return;
                  }
                  void applyBatchGroup(value === "ungrouped" ? null : Number(value));
                  event.currentTarget.value = "";
                }}
              >
                <option value="">{batchSaving ? "设置中…" : `设置分组（${selectedIds.size}）`}</option>
                <option value="ungrouped">未分组</option>
                {groups.map((group) => (
                  <option key={group.id} value={group.id}>
                    {group.name}
                  </option>
                ))}
              </select>
              <button type="button" className="panel__batch-action" onClick={exitBatchMode} disabled={batchSaving}>
                取消
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                className="panel__batch"
                aria-label="批量设置分组"
                title="批量设置分组"
                onClick={() => setBatchMode(true)}
              >
                <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
                  <rect x="2.5" y="3" width="4" height="4" rx="0.8" />
                  <rect x="9.5" y="3" width="4" height="4" rx="0.8" />
                  <path d="M4.5 11h7M8 8.5v5" />
                </svg>
              </button>
              <button
                type="button"
                className="panel__theme"
                aria-label={config.theme === "paper" ? "切换至 Raycast 深色主题" : "切换至暖色纸张主题"}
                title={config.theme === "paper" ? "切换至 Raycast 深色主题" : "切换至暖色纸张主题"}
                onClick={() => void toggleTheme()}
              >
                <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
                  {config.theme === "paper" ? (
                    <path d="M12.8 10.1A5.2 5.2 0 0 1 5.9 3.2 5.2 5.2 0 1 0 12.8 10.1Z" />
                  ) : (
                    <>
                      <circle cx="8" cy="8" r="2.6" />
                      <path d="M8 1.5v1.3M8 13.2v1.3M1.5 8h1.3M13.2 8h1.3M3.4 3.4l.9.9M11.7 11.7l.9.9M12.6 3.4l-.9.9M4.3 11.7l-.9.9" />
                    </>
                  )}
                </svg>
              </button>
              <button
                type="button"
                className="panel__settings"
                aria-label="设置"
                onClick={openSettings}
              >
                <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
                  <path d="M8 5.6a2.4 2.4 0 1 0 0 4.8 2.4 2.4 0 0 0 0-4.8Z" />
                  <path d="M13 9.1v-2.2l-1.3-.3a4 4 0 0 0-.5-1.1l.7-1.1-1.6-1.6-1.1.7a4 4 0 0 0-1.1-.5L7.9 1.7H5.7l-.3 1.3a4 4 0 0 0-1.1.5l-1.1-.7-1.6 1.6.7 1.1a4 4 0 0 0-.5 1.1l-1.3.3v2.2l1.3.3a4 4 0 0 0 .5 1.1l-.7 1.1 1.6 1.6 1.1-.7a4 4 0 0 0 1.1.5l.3 1.3h2.2l.3-1.3a4 4 0 0 0 1.1-.5l1.1.7 1.6-1.6-.7-1.1a4 4 0 0 0 .5-1.1l1.3-.3Z" />
                </svg>
              </button>
            </>
          )}
        </div>
      </div>

      {isSettings ? (
        <SettingsPage
          config={config}
          onSave={handleSaveSettings}
          onReset={handleResetSettings}
          onBack={closeSettings}
          onImported={handleImported}
          onOpacityPreview={setPreviewOpacity}
          onDockOpacityPreview={setPreviewDockOpacity}
          dockPreviewActive={isDocked}
        />
      ) : (
        <>
          <GroupTabs
            groups={groups}
            active={activeFilter}
            onSelect={handleSelectFilter}
            onCreate={createGroup}
            onRename={handleRenameGroup}
            onDelete={handleDeleteGroup}
          />

          {!batchMode && <InputBar onSubmit={handleCreateNote} />}

          {panelError && <div className="panel__error">{panelError}</div>}

          <NoteList
            notes={filteredNotes}
            groups={groups}
            loading={loading}
            batchMode={batchMode}
            selectedIds={selectedIds}
            onToggleSelected={toggleSelected}
            onUpdate={update}
            onDelete={remove}
            onMoveUp={(id) => void moveUp(id, groupFilterParam)}
            onMoveDown={(id) => void moveDown(id, groupFilterParam)}
            onMoveTo={(id, position) => void moveTo(id, position, groupFilterParam)}
          />

          <div className="panel__footer">
            <button
              type="button"
              className={`panel__hint-btn${hintOpen ? " panel__hint-btn--active" : ""}`}
              aria-label="使用提示"
              aria-expanded={hintOpen}
              onClick={() => setHintOpen((open) => !open)}
            >
              !
            </button>
            {hintOpen && (
              <p className="panel__hint-text">
                双击复制 · 分组 Tab 过滤 · 序号跳转 · 悬停编辑 · 可选备注 · 重复添加置顶 · 最多保留{" "}
                {config.max_items} 条 · 拖至边缘吸附为小图标
              </p>
            )}
          </div>
        </>
      )}
    </motion.div>
  );
}
