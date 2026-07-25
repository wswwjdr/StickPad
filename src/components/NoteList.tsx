import { AnimatePresence } from "framer-motion";
import type { Note } from "../types";
import { NoteItem } from "./NoteItem";

interface NoteListProps {
  notes: Note[];
  loading: boolean;
  onUpdate: (
    id: number,
    content: string,
    remark: string,
    isSensitive: boolean,
  ) => Promise<void>;
  onDelete: (id: number) => void;
  onMoveUp: (id: number) => void;
  onMoveDown: (id: number) => void;
  onMoveTo: (id: number, position: number) => void;
}

export function NoteList({
  notes,
  loading,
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
