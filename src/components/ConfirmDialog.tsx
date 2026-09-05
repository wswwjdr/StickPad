import { useEffect, useRef, type KeyboardEvent } from "react";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description: string;
  confirmLabel: string;
  cancelLabel?: string;
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

/**
 * 可复用于不可逆操作的应用内确认弹窗。
 *
 * 由调用方完全控制打开、关闭和提交状态：只有确认操作成功后才应将 `open` 设为 `false`，
 * 从而在异步操作失败时保留弹窗和上下文，方便用户重试或取消。
 */
export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel,
  cancelLabel = "取消",
  busy = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const cancelButtonRef = useRef<HTMLButtonElement>(null);

  /**
   * 弹窗打开后将焦点置于取消按钮，避免危险操作因按下 Enter 被意外执行。
   */
  useEffect(() => {
    if (open) {
      cancelButtonRef.current?.focus();
    }
  }, [open]);

  /**
   * 在未提交时允许通过 Escape 关闭弹窗，提交过程中必须等待当前操作结束。
   */
  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape" && !busy) {
      event.preventDefault();
      onCancel();
    }
  };

  /**
   * 仅在未提交时响应遮罩点击，防止异步提交期间误关闭弹窗。
   */
  const handleBackdropMouseDown = () => {
    if (!busy) {
      onCancel();
    }
  };

  if (!open) {
    return null;
  }

  return (
    <div className="confirm-dialog__backdrop" onMouseDown={handleBackdropMouseDown}>
      <div
        className="confirm-dialog"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-dialog-title"
        aria-describedby="confirm-dialog-description"
        onKeyDown={handleKeyDown}
        onMouseDown={(event) => event.stopPropagation()}
      >
        <h2 id="confirm-dialog-title" className="confirm-dialog__title">
          {title}
        </h2>
        <p id="confirm-dialog-description" className="confirm-dialog__description">
          {description}
        </p>
        <div className="confirm-dialog__actions">
          <button
            ref={cancelButtonRef}
            type="button"
            className="confirm-dialog__button confirm-dialog__button--secondary"
            disabled={busy}
            onClick={onCancel}
          >
            {cancelLabel}
          </button>
          <button
            type="button"
            className="confirm-dialog__button confirm-dialog__button--danger"
            disabled={busy}
            onClick={onConfirm}
          >
            {busy ? "处理中…" : confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
