# StickPad

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

**Windows 悬浮便贴板** — 手动保存文本与链接，双击复制，托盘呼出，数据仅存本地。

[English README](README.en.md)

---

## 预览

### 主界面

![非吸附的主界面状态](docs/非吸附的主界面状态.png)

### 吸附激活

![吸附激活](docs/吸附激活.png)

### 边缘隐藏

![吸附边缘隐藏状态](docs/吸附边缘隐藏状态.png)

---

## 功能

- **托盘驻留** — 左键显示/隐藏，关闭窗口不退出进程
- **无边框悬浮窗** — 置顶、可拖拽，记住位置与可见性
- **快速复制** — 双击条目写入剪贴板，带扫光与「已复制」反馈
- **手动排序** — 上移、下移、跳转到指定位置
- **分组** — 顶部 Tab 过滤；一笔记一组；新建归属当前组
- **去重新增** — 相同内容自动置顶，备注可选覆盖
- **敏感标记** — 列表预览脱敏（复制与备份仍为明文，见下方说明）
- **边缘吸附** — 拖至屏幕上/左/右边缘缩为 44×44 小图标，悬停展开
- **双主题** — 暖色纸张 / Raycast 风格深色
- **导入导出** — JSON 备份（`.stickpad.json`），便于迁移与备份
- **可配置** — 窗口尺寸、透明度、条目上限

---

## 下载

> 首个 Release 发布前，请自行构建（见下方「从源码构建」）。

Release 发布后，可在 [GitHub Releases](https://github.com/wswwjdr/StickPad/releases) 下载：

| 文件 | 说明 |
|------|------|
| `stickpad.exe` | 便携版，推荐 |
| `StickPad_*_x64-setup.exe` | NSIS 安装包 |

---

## 平台

**目前仅支持 Windows 10/11**（依赖 WebView2，系统已内置）。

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
- 「敏感标记」仅在列表预览中脱敏显示；**双击复制、导出备份均为明文**
- 导入备份会按 **id** 合并分组，再按 **id + 创建时间** 合并便贴（双键一致则更新；同 id 不同时间则保留双方；本地多出的保留），并**替换**设置，操作前会弹出确认
- **版本升级**：启动时会为旧库追加 `group_id` 列；涉及更大表结构变更前请先在设置页导出备份，避免数据不兼容

---

## 许可证

[MIT](LICENSE) © 2026 [wswwjdr](https://github.com/wswwjdr)
