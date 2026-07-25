/**
 * 敏感便贴列表预览脱敏：保留首尾各 2 位，中间以 • 替代。
 * 长度 ≤ 2 时原文展示；≤ 4 时仅保留前 2 位并脱敏剩余字符。
 */
export function maskSensitiveContent(content: string): string {
  const len = content.length;
  if (len <= 2) {
    return content;
  }

  if (len <= 4) {
    const head = content.slice(0, 2);
    return head + "•".repeat(len - 2);
  }

  const head = content.slice(0, 2);
  const tail = content.slice(-2);
  return head + "•".repeat(len - 4) + tail;
}
