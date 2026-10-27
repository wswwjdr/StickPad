# StickPad

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)
![Local](https://img.shields.io/badge/data-local%20only-green)

**随手记、双击复制、不打断思路。**

StickPad 是一款面向 Windows 的极简悬浮便贴板：把临时文本、链接、代码片段收进一块始终置顶的面板，双击即可写入剪贴板。无需登录、不联网、数据只存本机——专治「剪贴板一闪而过、记事本又太重」的中间地带。

它不是 Notion / OneNote 的替代品，也不是系统剪贴板历史。它只做一件事：**快速收集，随时复用。**

[English README](README.en.md) · [下载 Releases](https://github.com/wswwjdr/StickPad/releases)

---

## 适合谁

- 写代码时要反复粘贴同一段命令、路径、token、snippet
- 写稿 / 办公时临时囤积链接、文案、待办一句
- 不想为「随手记」再开一个带账号、同步、侧栏的全能笔记

不适合：需要云同步、多端协作、富文本长文写作的场景——请继续用你现有的笔记软件。

---

## 为什么值得试

| 痛点 | StickPad 怎么做 |
|------|----------------|
| 剪贴板只会留「最后一条」 | 手动保存条目，列表常驻，双击复制 |
| 记事本 / 笔记软件太重 | 无边框悬浮窗 + 托盘呼出，关掉窗口不退出 |
| 不想登录、不想上云 | 纯本地 SQLite，exe 旁 `data/`，零网络 |
| 占屏太烦 | 拖到屏幕边缘缩成 44×44 小图标，悬停再展开 |

---

## 30 秒上手

1. 下载 [便携版 `stickpad.exe`](https://github.com/wswwjdr/StickPad/releases)（或安装包）
2. 运行后看系统托盘：左键显示 / 隐藏面板
3. 把文本或链接加进去 → **双击条目** 写入剪贴板
4. 需要清屏时，拖到上 / 左 / 右边缘吸附隐藏

> 若 Releases 尚未有构建产物，见下方「从源码构建」。

| 文件 | 说明 |
|------|------|
| `stickpad.exe` | 便携版，推荐 |
| `StickPad_*_x64-setup.exe` | NSIS 安装包 |

**平台：** Windows 10/11（依赖系统自带的 WebView2）

---

## 预览

### 主界面 — 悬浮列表，一目了然

![非吸附的主界面状态](docs/非吸附的主界面状态.png)

### 吸附激活 — 贴边仍可操作

![吸附激活](docs/吸附激活.png)

### 边缘隐藏 — 缩成小图标，悬停展开

![吸附边缘隐藏状态](docs/吸附边缘隐藏状态.png)

---

## 功能一览

- **托盘驻留** — 左键显示/隐藏，关闭窗口不退出进程
- **无边框悬浮窗** — 置顶、可拖拽，记住位置与可见性
- **快速复制** — 双击写入剪贴板，带扫光与「已复制」反馈
- **手动排序** — 上移、下移、跳转到指定位置
- **分组** — 顶部 Tab 过滤；一笔记一组；新建归属当前组；标题栏可批量改组
- **去重新增** — 相同内容自动置顶，备注可选覆盖
- **敏感标记** — 列表预览脱敏（复制与备份仍为明文，见下方）
- **边缘吸附** — 上 / 左 / 右边缘缩为 44×44，悬停展开
- **双主题** — 暖色纸张 / Raycast 风格深色
- **导入导出** — JSON 备份（`.stickpad.json`）
- **可配置** — 窗口尺寸、窗口 / 吸附图标透明度

---

## 从源码构建

### 环境要求

- Node.js ≥ 18
- Rust ≥ 1.77
- Windows 10/11

### 开发

```bash
npm install
npm run tauri dev
```

### 构建

```bash
npm run tauri build
```

产物位于 `src-tauri/target/release/`。

---

## 数据与隐私

- 所有数据保存在 exe 同目录 `data/stickpad.db`，**不上传、不联网**
- 「敏感标记」仅在列表预览中脱敏；**双击复制、导出备份均为明文**
- 导入备份会按 **id** 合并分组，再按 **id + 创建时间** 合并便贴（双键一致则更新；同 id 不同时间则保留双方；本地多出的保留），并**替换**设置，操作前会弹出确认

---

## 许可证

[MIT](LICENSE) © 2026 [wswwjdr](https://github.com/wswwjdr)
