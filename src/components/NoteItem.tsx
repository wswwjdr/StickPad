import { AnimatePresence, motion } from "framer-motion";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { copyNote } from "../api/notes";
import type { Group, Note } from "../types";
import { maskSensitiveContent } from "../utils/maskContent";

interface NoteItemProps {
  note: Note;
  index: number;
  total: number;
  groups: Group[];
  batchMode: boolean;
  selected: boolean;
  onToggleSelected: (id: number) => void;
  onUpdate: (
    id: number,
    content: string,
    remark: string,
    isSensitive: boolean,
    groupId: number | null,
  ) => Promise<void>;
  onDelete: (id: number) => void;
  onMoveUp: (id: number) => void;
  onMoveDown: (id: number) => void;
  onMoveTo: (id: number, position: number) => void;
}

export function NoteItem({
  note,
  index,
  total,
  groups,
  batchMode,
  selected,
  onToggleSelected,
  onUpdate,
  onDelete,
  onMoveUp,
  onMoveDown,
  onMoveTo,
}: NoteItemProps) {
  const [copied, setCopied] = useState(false);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(note.content);
  const [remarkDraft, setRemarkDraft] = useState(note.remark);
  const [sensitiveDraft, setSensitiveDraft] = useState(note.is_sensitive);
  const [groupDraft, setGroupDraft] = useState<number | null>(note.group_id);
  const [saving, setSaving] = useState(false);
  const [positionEditing, setPositionEditing] = useState(false);
  const [positionDraft, setPositionDraft] = useState(String(index));
  const inputRef = useRef<HTMLInputElement>(null);
  const editColRef = useRef<HTMLDivElement>(null);
  const positionInputRef = useRef<HTMLInputElement>(null);
  const committingRef = useRef(false);

  useEffect(() => {
    if (!editing) {
      setDraft(note.content);
      setRemarkDraft(note.remark);
      setSensitiveDraft(note.is_sensitive);
      setGroupDraft(note.group_id);
    }
  }, [note.content, note.remark, note.is_sensitive, note.group_id, editing]);

  useEffect(() => {
    if (!positionEditing) {
      setPositionDraft(String(index));
    }
  }, [index, positionEditing]);

  useEffect(() => {
    if (editing) {
      inputRef.current?.focus();
      inputRef.current?.select();
    }
  }, [editing]);

  useEffect(() => {
    if (positionEditing) {
      positionInputRef.current?.focus();
      positionInputRef.current?.select();
    }
  }, [positionEditing]);

  /**
   * 处理双击复制；批量模式下条目仅用于选择，禁止触发复制。
   */
  const handleDoubleClick = async () => {
    if (batchMode || editing || positionEditing) {
      return;
    }
    await copyNote(note.content);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 900);
  };

  const cancelEdit = () => {
    setDraft(note.content);
    setRemarkDraft(note.remark);
    setSensitiveDraft(note.is_sensitive);
    setGroupDraft(note.group_id);
    setEditing(false);
  };

  const commitEdit = async () => {
    if (committingRef.current) {
      return;
    }
    const trimmed = draft.trim();
    const trimmedRemark = remarkDraft.trim();
    if (!trimmed) {
      cancelEdit();
      return;
    }
    if (
      trimmed === note.content &&
      trimmedRemark === note.remark &&
      sensitiveDraft === note.is_sensitive &&
      groupDraft === note.group_id
    ) {
      setEditing(false);
      return;
    }
    committingRef.current = true;
    setSaving(true);
    try {
      await onUpdate(note.id, trimmed, trimmedRemark, sensitiveDraft, groupDraft);
      setEditing(false);
    } catch {
      setDraft(note.content);
      setRemarkDraft(note.remark);
      setSensitiveDraft(note.is_sensitive);
      setGroupDraft(note.group_id);
      setEditing(false);
    } finally {
      committingRef.current = false;
      setSaving(false);
    }
  };

  const handleEditKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      void commitEdit();
    } else if (e.key === "Escape") {
      e.preventDefault();
      cancelEdit();
    }
  };

  // 编辑区内切换输入框时不保存，焦点真正离开编辑区后再提交
  const handleEditBlur = () => {
    window.requestAnimationFrame(() => {
      if (!editColRef.current?.contains(document.activeElement)) {
        void commitEdit();
      }
    });
  };

  const cancelPositionEdit = () => {
    setPositionDraft(String(index));
    setPositionEditing(false);
  };

  const commitPositionEdit = () => {
    const target = Number.parseInt(positionDraft, 10);
    if (!Number.isFinite(target) || target < 1 || target > total || target === index) {
      cancelPositionEdit();
      return;
    }
    setPositionEditing(false);
    void onMoveTo(note.id, target);
  };

  const handlePositionKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      commitPositionEdit();
    } else if (e.key === "Escape") {
      e.preventDefault();
      cancelPositionEdit();
    }
  };

  const canMoveUp = index > 1;
  const canMoveDown = index < total;
  const hasRemark = note.remark.length > 0;

  return (
    <motion.div
      className={`note-item${editing ? " note-item--editing" : ""}${batchMode ? " note-item--batch" : ""}${selected ? " note-item--selected" : ""}`}
      layout
      initial={{ opacity: 0, y: 6 }}
      animate={{
        opacity: 1,
        y: 0,
        scale: copied ? [1, 1.012, 1] : 1,
      }}
      exit={{ opacity: 0, x: -12, transition: { duration: 0.15 } }}
      transition={{
        duration: copied ? 0.35 : 0.2,
        ease: copied ? [0.22, 1, 0.36, 1] : [0.22, 1, 0.36, 1],
      }}
      onClick={() => {
        if (batchMode) {
          onToggleSelected(note.id);
        }
      }}
      onDoubleClick={() => void handleDoubleClick()}
    >
      <AnimatePresence>
        {copied && (
          <>
            <motion.span
              className="note-item__copy-accent"
              initial={{ scaleY: 0, opacity: 0 }}
              animate={{ scaleY: 1, opacity: 1 }}
              exit={{ scaleY: 0, opacity: 0 }}
              transition={{ type: "spring", stiffness: 520, damping: 32 }}
            />
            <motion.span
              className="note-item__copy-shimmer"
              initial={{ x: "-120%", opacity: 0 }}
              animate={{ x: "120%", opacity: [0, 0.55, 0] }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.55, ease: [0.22, 1, 0.36, 1] }}
            />
            <motion.span
              className="note-item__copy-toast"
              initial={{ opacity: 0, scale: 0.82, y: "-40%" }}
              animate={{ opacity: 1, scale: 1, y: "-50%" }}
              exit={{
                opacity: 0,
                scale: 0.9,
                y: "-45%",
                transition: { duration: 0.18, ease: "easeIn" },
              }}
              transition={{
                type: "spring",
                stiffness: 480,
                damping: 26,
              }}
            >
              <span className="note-item__copy-toast-icon" aria-hidden="true">
                <svg viewBox="0 0 12 12" width="12" height="12">
                  <path
                    d="M2.5 6.2 4.8 8.5 9.5 3.5"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.6"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                </svg>
              </span>
              已复制
            </motion.span>
          </>
        )}
      </AnimatePresence>
      {batchMode ? (
        <label className="note-item__selection" onClick={(e) => e.stopPropagation()}>
          <input
            type="checkbox"
            checked={selected}
            onChange={() => onToggleSelected(note.id)}
            aria-label={`选择便贴 ${index}`}
          />
        </label>
      ) : (
        <div className="note-item__index-wrap">
        {positionEditing ? (
          <input
            ref={positionInputRef}
            type="text"
            inputMode="numeric"
            className="note-item__index-input"
            value={positionDraft}
            onChange={(e) => setPositionDraft(e.target.value)}
            onKeyDown={handlePositionKeyDown}
            onBlur={commitPositionEdit}
            onClick={(e) => e.stopPropagation()}
          />
        ) : (
          <button
            type="button"
            className="note-item__index"
            aria-label={`序号 ${index}，点击移动到指定位置`}
            title="点击输入目标序号"
            onClick={(e) => {
              e.stopPropagation();
              setPositionEditing(true);
            }}
          >
            {index}
          </button>
        )}
        </div>
      )}
      <div className="note-item__body">
        {editing ? (
          <div className="note-item__edit-col" ref={editColRef}>
            <input
              ref={inputRef}
              type="text"
              className="note-item__input"
              value={draft}
              disabled={saving}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={handleEditKeyDown}
              onBlur={handleEditBlur}
            />
            <input
              type="text"
              className="note-item__input note-item__input--remark"
              placeholder="备注（可选）"
              value={remarkDraft}
              disabled={saving}
              onChange={(e) => setRemarkDraft(e.target.value)}
              onKeyDown={handleEditKeyDown}
              onBlur={handleEditBlur}
            />
            <label className="note-item__group-label">
              <span className="note-item__group-caption">分组</span>
              <select
                className="note-item__group-select"
                value={groupDraft ?? ""}
                disabled={saving}
                onChange={(e) => {
                  const value = e.target.value;
                  setGroupDraft(value === "" ? null : Number(value));
                }}
                onBlur={handleEditBlur}
              >
                <option value="">无分组</option>
                {groups.map((group) => (
                  <option key={group.id} value={group.id}>
                    {group.name}
                  </option>
                ))}
              </select>
            </label>
            <div className="note-item__edit-footer">
              <label
                className="note-item__sensitive"
                onMouseDown={(e) => e.preventDefault()}
                onClick={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  if (!saving) {
                    setSensitiveDraft((prev) => !prev);
                  }
                }}
              >
                <input
                  type="checkbox"
                  checked={sensitiveDraft}
                  disabled={saving}
                  readOnly
                  tabIndex={-1}
                />
                <span>标记为敏感</span>
              </label>
              <button
                type="button"
                className="note-item__confirm"
                aria-label="保存编辑"
                disabled={saving}
                onMouseDown={(e) => e.preventDefault()}
                onClick={(e) => {
                  e.stopPropagation();
                  void commitEdit();
                }}
              >
                <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
                  <path d="m3.5 8.2 3 3 6-6.5" />
                </svg>
              </button>
            </div>
          </div>
        ) : (
          <div
            className="note-item__text"
            title={[
              note.is_sensitive ? maskSensitiveContent(note.content) : note.content,
              ...(hasRemark ? [note.remark] : []),
            ].join("\n")}
          >
            <span className="note-item__content">
              {note.is_sensitive ? maskSensitiveContent(note.content) : note.content}
            </span>
            {hasRemark && <span className="note-item__remark">{note.remark}</span>}
          </div>
        )}
      </div>
      {!editing && !batchMode && (
        <div className="note-item__actions">
          <button
            type="button"
            className="note-item__move"
            aria-label="上移"
            disabled={!canMoveUp}
            onClick={(e) => {
              e.stopPropagation();
              void onMoveUp(note.id);
            }}
          >
            <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
              <path d="m8 12.5 0-9M4.5 7 8 3.5 11.5 7" />
            </svg>
          </button>
          <button
            type="button"
            className="note-item__move"
            aria-label="下移"
            disabled={!canMoveDown}
            onClick={(e) => {
              e.stopPropagation();
              void onMoveDown(note.id);
            }}
          >
            <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
              <path d="M8 3.5v9M4.5 9 8 12.5 11.5 9" />
            </svg>
          </button>
          <button
            type="button"
            className="note-item__edit"
            aria-label="编辑"
            onClick={(e) => {
              e.stopPropagation();
              setEditing(true);
            }}
          >
            <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
              <path d="m10.8 2.5 2.7 2.7M3 13l1-3.6 6.9-6.9 2.7 2.7-6.9 6.9L3 13Z" />
            </svg>
          </button>
          <button
            type="button"
            className="note-item__delete"
            aria-label="删除"
            onClick={(e) => {
              e.stopPropagation();
              void onDelete(note.id);
            }}
          >
            <svg className="panel__icon" viewBox="0 0 16 16" aria-hidden="true">
              <path d="m4 4 8 8M12 4l-8 8" />
            </svg>
          </button>
        </div>
      )}
    </motion.div>
  );
}
