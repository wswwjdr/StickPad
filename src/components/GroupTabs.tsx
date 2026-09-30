import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
} from "react";
import { createPortal } from "react-dom";
import { ConfirmDialog } from "./ConfirmDialog";
import type { Group, GroupFilter } from "../types";

interface GroupTabsProps {
  groups: Group[];
  active: GroupFilter;
  onSelect: (filter: GroupFilter) => void;
  onCreate: (name: string) => Promise<Group>;
  onRename: (id: number, name: string) => Promise<void>;
  onDelete: (id: number) => Promise<void>;
}

/**
 * 顶部分组 Tab：「全部」+ 用户分组 + 固定「未分组」；支持新建、改名、删除。
 */
export function GroupTabs({
  groups,
  active,
  onSelect,
  onCreate,
  onRename,
  onDelete,
}: GroupTabsProps) {
  const [creating, setCreating] = useState(false);
  const [createDraft, setCreateDraft] = useState("");
  const [renamingId, setRenamingId] = useState<number | null>(null);
  const [renameDraft, setRenameDraft] = useState("");
  const [deletingGroup, setDeletingGroup] = useState<Group | null>(null);
  const [contextMenu, setContextMenu] = useState<{
    group: Group;
    x: number;
    y: number;
  } | null>(null);
  const [busy, setBusy] = useState(false);
  const createInputRef = useRef<HTMLInputElement>(null);
  const renameInputRef = useRef<HTMLInputElement>(null);
  const contextMenuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (creating) {
      createInputRef.current?.focus();
    }
  }, [creating]);

  useEffect(() => {
    if (renamingId !== null) {
      renameInputRef.current?.focus();
      renameInputRef.current?.select();
    }
  }, [renamingId]);

  useEffect(() => {
    if (!contextMenu) {
      return;
    }

    const closeMenu = () => setContextMenu(null);
    const handlePointerDown = (event: PointerEvent) => {
      if (!contextMenuRef.current?.contains(event.target as Node)) {
        closeMenu();
      }
    };
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        closeMenu();
      }
    };

    document.addEventListener("pointerdown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    window.addEventListener("resize", closeMenu);
    window.addEventListener("scroll", closeMenu, true);
    return () => {
      document.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
      window.removeEventListener("resize", closeMenu);
      window.removeEventListener("scroll", closeMenu, true);
    };
  }, [contextMenu !== null]);

  useLayoutEffect(() => {
    if (contextMenu) {
      contextMenuRef.current?.querySelector("button")?.focus();
    }
  }, [contextMenu?.group.id]);

  useLayoutEffect(() => {
    const menu = contextMenuRef.current;
    if (!contextMenu || !menu) {
      return;
    }

    const bounds = menu.getBoundingClientRect();
    const x = Math.max(8, Math.min(contextMenu.x, window.innerWidth - bounds.width - 8));
    const y = Math.max(8, Math.min(contextMenu.y, window.innerHeight - bounds.height - 8));
    if (x !== contextMenu.x || y !== contextMenu.y) {
      setContextMenu((current) => (current ? { ...current, x, y } : current));
    }
  }, [contextMenu]);

  const handleContextMenuKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      setContextMenu(null);
      return;
    }
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") {
      return;
    }

    const items = Array.from(
      contextMenuRef.current?.querySelectorAll<HTMLButtonElement>("button") ?? [],
    );
    const currentIndex = items.indexOf(document.activeElement as HTMLButtonElement);
    const direction = event.key === "ArrowDown" ? 1 : -1;
    const nextIndex = (currentIndex + direction + items.length) % items.length;
    event.preventDefault();
    items[nextIndex]?.focus();
  };

  const openRename = (group: Group) => {
    setContextMenu(null);
    setRenamingId(group.id);
    setRenameDraft(group.name);
  };

  const openDelete = (group: Group) => {
    setContextMenu(null);
    setDeletingGroup(group);
  };

  const finishCreate = async () => {
    const name = createDraft.trim();
    if (!name || busy) {
      setCreating(false);
      setCreateDraft("");
      return;
    }
    setBusy(true);
    try {
      const group = await onCreate(name);
      setCreating(false);
      setCreateDraft("");
      onSelect(group.id);
    } catch {
      // 错误由 hook 上报；保留输入以便修改
    } finally {
      setBusy(false);
    }
  };

  const finishRename = async () => {
    if (renamingId === null || busy) {
      return;
    }
    const name = renameDraft.trim();
    const current = groups.find((g) => g.id === renamingId);
    if (!name || !current || name === current.name) {
      setRenamingId(null);
      setRenameDraft("");
      return;
    }
    setBusy(true);
    try {
      await onRename(renamingId, name);
      setRenamingId(null);
      setRenameDraft("");
    } catch {
      // 保留草稿
    } finally {
      setBusy(false);
    }
  };

  const handleCreateKeyDown = (e: ReactKeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing || e.key === "Process") {
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      void finishCreate();
    } else if (e.key === "Escape") {
      e.preventDefault();
      setCreating(false);
      setCreateDraft("");
    }
  };

  const handleRenameKeyDown = (e: ReactKeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing || e.key === "Process") {
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      void finishRename();
    } else if (e.key === "Escape") {
      e.preventDefault();
      setRenamingId(null);
      setRenameDraft("");
    }
  };

  const handleCreateSubmit = (e: FormEvent) => {
    e.preventDefault();
    void finishCreate();
  };

  /**
   * 确认后删除暂存分组，并在删除当前分组时切回「全部」。
   */
  const confirmDelete = async () => {
    if (deletingGroup === null || busy) {
      return;
    }
    setBusy(true);
    try {
      await onDelete(deletingGroup.id);
      if (active === deletingGroup.id) {
        onSelect("all");
      }
      setDeletingGroup(null);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="group-tabs" role="tablist" aria-label="分组">
      <div className="group-tabs__scroll">
        <button
          type="button"
          role="tab"
          aria-selected={active === "all"}
          className={`group-tabs__tab${active === "all" ? " group-tabs__tab--active" : ""}`}
          onClick={() => onSelect("all")}
        >
          全部
        </button>
        {groups.map((group) =>
          renamingId === group.id ? (
            <input
              key={group.id}
              ref={renameInputRef}
              type="text"
              className="group-tabs__rename"
              value={renameDraft}
              disabled={busy}
              onChange={(e) => setRenameDraft(e.target.value)}
              onKeyDown={handleRenameKeyDown}
              onBlur={() => void finishRename()}
              aria-label="重命名分组"
            />
          ) : (
            <div
              key={group.id}
              className={`group-tabs__item${active === group.id ? " group-tabs__item--active" : ""}`}
            >
              <button
                type="button"
                role="tab"
                aria-selected={active === group.id}
                aria-haspopup="menu"
                aria-expanded={contextMenu?.group.id === group.id}
                className="group-tabs__tab"
                onClick={() => onSelect(group.id)}
                onContextMenu={(event) => {
                  event.preventDefault();
                  setContextMenu({ group, x: event.clientX, y: event.clientY });
                }}
                title="右键管理分组"
              >
                {group.name}
              </button>
            </div>
          ),
        )}
        <button
          type="button"
          role="tab"
          aria-selected={active === "ungrouped"}
          className={`group-tabs__tab${active === "ungrouped" ? " group-tabs__tab--active" : ""}`}
          onClick={() => onSelect("ungrouped")}
        >
          未分组
        </button>
        {creating ? (
          <form className="group-tabs__create-form" onSubmit={handleCreateSubmit}>
            <input
              ref={createInputRef}
              type="text"
              className="group-tabs__create-input"
              placeholder="分组名称"
              value={createDraft}
              disabled={busy}
              onChange={(e) => setCreateDraft(e.target.value)}
              onKeyDown={handleCreateKeyDown}
              onBlur={() => void finishCreate()}
            />
          </form>
        ) : (
          <button
            type="button"
            className="group-tabs__add"
            aria-label="新建分组"
            title="新建分组"
            onClick={() => {
              setCreating(true);
              setCreateDraft("");
            }}
          >
            +
          </button>
        )}
      </div>
      {contextMenu &&
        createPortal(
          <div
            ref={contextMenuRef}
            className="group-tabs__context-menu"
            role="menu"
            aria-label={`${contextMenu.group.name} 分组操作`}
            style={{ left: contextMenu.x, top: contextMenu.y }}
            onContextMenu={(event) => event.preventDefault()}
            onKeyDown={handleContextMenuKeyDown}
          >
            <button
              type="button"
              role="menuitem"
              disabled={busy}
              onClick={() => openRename(contextMenu.group)}
            >
              编辑分组
            </button>
            <button
              type="button"
              role="menuitem"
              className="group-tabs__context-menu-danger"
              disabled={busy}
              onClick={() => openDelete(contextMenu.group)}
            >
              删除分组
            </button>
          </div>,
          document.body,
        )}
      <ConfirmDialog
        open={deletingGroup !== null}
        title="删除分组？"
        description={
          deletingGroup === null
            ? ""
            : `删除分组「${deletingGroup.name}」后，其中的便贴将保留并变为未分组。`
        }
        confirmLabel="删除分组"
        busy={busy}
        onConfirm={() => void confirmDelete()}
        onCancel={() => setDeletingGroup(null)}
      />
    </div>
  );
}
