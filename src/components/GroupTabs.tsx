import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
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
  const [busy, setBusy] = useState(false);
  const createInputRef = useRef<HTMLInputElement>(null);
  const renameInputRef = useRef<HTMLInputElement>(null);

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

  const handleCreateKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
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

  const handleRenameKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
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
                className="group-tabs__tab"
                onClick={() => onSelect(group.id)}
                onDoubleClick={(e) => {
                  e.preventDefault();
                  setRenamingId(group.id);
                  setRenameDraft(group.name);
                }}
                title="双击重命名"
              >
                {group.name}
              </button>
              <div className="group-tabs__item-actions">
                <button
                  type="button"
                  className="group-tabs__icon-btn"
                  aria-label={`重命名 ${group.name}`}
                  title="重命名"
                  onClick={(e) => {
                    e.stopPropagation();
                    setRenamingId(group.id);
                    setRenameDraft(group.name);
                  }}
                >
                  <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
                    <path
                      d="m10.8 2.5 2.7 2.7M3 13l1-3.6 6.9-6.9 2.7 2.7-6.9 6.9L3 13Z"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.5"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                    />
                  </svg>
                </button>
                <button
                  type="button"
                  className="group-tabs__icon-btn group-tabs__icon-btn--danger"
                  aria-label={`删除 ${group.name}`}
                  title="删除分组（笔记保留为无分组）"
                  disabled={busy}
                  onClick={(e) => {
                    e.stopPropagation();
                    setDeletingGroup(group);
                  }}
                >
                  <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
                    <path
                      d="m4 4 8 8M12 4l-8 8"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.5"
                      strokeLinecap="round"
                    />
                  </svg>
                </button>
              </div>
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
