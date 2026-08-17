import { useState, type FormEvent, type KeyboardEvent } from "react";

interface InputBarProps {
  onSubmit: (content: string, remark: string) => Promise<void>;
}

export function InputBar({ onSubmit }: InputBarProps) {
  const [value, setValue] = useState("");
  const [remark, setRemark] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const submit = async () => {
    const trimmed = value.trim();
    if (!trimmed || submitting) {
      return;
    }
    setSubmitting(true);
    try {
      await onSubmit(trimmed, remark.trim());
      setValue("");
      setRemark("");
    } finally {
      setSubmitting(false);
    }
  };

  /**
   * 回车提交当前输入。组字过程中的回车只确认拼音，不提交便贴。
   *
   * @param e 输入框键盘事件
   * @returns 无返回值
   */
  const handleKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing || e.key === "Process") {
      return;
    }
    if (e.key === "Enter") {
      e.preventDefault();
      void submit();
    }
  };

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    void submit();
  };

  return (
    <form className="input-bar" onSubmit={handleSubmit}>
      <input
        type="text"
        className="input-bar__field"
        placeholder="添加文本或链接…"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={handleKeyDown}
        autoFocus
        spellCheck={false}
      />
      <input
        type="text"
        className="input-bar__field input-bar__field--remark"
        placeholder="备注（可选）"
        value={remark}
        onChange={(e) => setRemark(e.target.value)}
        onKeyDown={handleKeyDown}
        spellCheck={false}
      />
    </form>
  );
}
