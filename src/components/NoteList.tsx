import { AnimatePresence } from "framer-motion";
import type { Group, Note } from "../types";
import { NoteItem } from "./NoteItem";

interface NoteListProps {
  notes: Note[];
  groups: Group[];
  loading: boolean;
  batchMode: boolean;
  selectedIds: ReadonlySet<number>;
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

/**
 * 渲染当前分组筛选结果，并在批量模式下将条目交互切换为选择操作。
 */
export function NoteList({
  notes,
  groups,
  loading,
  batchMode,
  selectedIds,
  onToggleSelected,
  onUpdate,
  onDelete,
  onMoveUp,
  onMoveDown,
  onMoveTo,
}: NoteListProps) {
  if (loading) {
    return <div className="note-list__empty">加载中…</div>;
  }

  if (notes.length === 0) {
    return (
      <div className="note-list__empty">
        <p>还没有内容</p>
        <p className="note-list__hint">在上方输入后按 Enter 添加</p>
      </div>
    );
  }

  return (
    <div className="note-list">
      <AnimatePresence initial={false} mode="popLayout">
        {notes.map((note, i) => (
          <NoteItem
            key={note.id}
            note={note}
            index={i + 1}
            total={notes.length}
            groups={groups}
            batchMode={batchMode}
            selected={selectedIds.has(note.id)}
            onToggleSelected={onToggleSelected}
            onUpdate={onUpdate}
            onDelete={onDelete}
            onMoveUp={onMoveUp}
            onMoveDown={onMoveDown}
            onMoveTo={onMoveTo}
          />
        ))}
      </AnimatePresence>
    </div>
  );
}
