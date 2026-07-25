import type { SnapEdge } from "../types";

interface DockIconProps {
  edge: SnapEdge | null;
  onMouseEnter: () => void;
  onMouseDown: () => void;
}

export function DockIcon({ edge, onMouseEnter, onMouseDown }: DockIconProps) {
  const edgeClass = edge ? `dock-icon--${edge}` : "";

  return (
    <div
      className={`dock-icon ${edgeClass}`.trim()}
      data-tauri-drag-region
      onMouseEnter={onMouseEnter}
      onMouseDown={onMouseDown}
      aria-label="StickPad 吸附图标"
    >
      <span className="dock-icon__mark" aria-hidden="true">
        <svg className="dock-icon__icon" viewBox="0 0 16 16">
          <path d="M4 2.5h8v11H4z" />
          <path d="M6.2 5.5h3.6M6.2 8h3.6M6.2 10.5h2.2" />
        </svg>
      </span>
    </div>
  );
}
