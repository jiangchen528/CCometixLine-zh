# CCometixLine-zh（汉化版）

[CCometixLine](https://github.com/Haleclipse/CCometixLine) 的**简体中文汉化 fork**，基于官方 v2.0.1。
原项目由 [Haleclipse](https://github.com/Haleclipse) 开发，MIT 许可证；本项目遵循同一许可证。

## 汉化范围

- TUI 配置界面（`ccline -c`）：菜单、面板、对话框、帮助、按键提示
- CLI：`--help`、`preview` / `update` / `mod` 子命令输出、错误提示
- 指标名称与摘要（指标库、检查器所用）
- 内置预设描述与状态栏运行时文案（如 `已冷却`、`命中 94%`、`可更新`）
- 预设命名与重复预设的错误提示

保留英文：配置枚举值（`cometix`、`powerline`、`nerd` 等）、格式占位符（`{pct}%`）、快捷键名、专有名词（Claude Code / ccline / Nerd Font 等）——这些是配置契约的一部分，翻译会破坏功能。

## 在另一台电脑上安装

### 方式一：从源码构建（推荐，需要 Rust 1.88+）

```bash
git clone https://github.com/jiangchen528/CCometixLine-zh.git
cd CCometixLine-zh
cargo build --release
mkdir -p ~/.claude/ccline
cp target/release/ccometixline ~/.claude/ccline/ccline   # Windows: ccline.exe
```

Windows（Git Bash）同样适用，`ccline` 换成 `ccline.exe` 即可。

### 方式二：直接复制二进制

如果你已有一台机器上编译好的 `ccline`（本仓库不含预编译产物），直接把它放到新机器的 `~/.claude/ccline/ccline`（Windows 为 `%USERPROFILE%\.claude\ccline\ccline.exe`）。

## 接入 Claude Code

编辑 `~/.claude/settings.json`：

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.claude/ccline/ccline",
    "padding": 0
  }
}
```

Windows 上 `~` 可用（Claude Code 2.1.47+）。也可以运行 `ccline`，首次运行向导会自动帮你接入。

重启 Claude Code 会话后生效；运行 `ccline -c` 进入中文配置界面。

## ⚠️ 更新注意

不要运行 `npm update -g @cometix/ccline`，也不要让 ccline 自动更新——那会把中文版覆盖回官方英文版。
更新汉化版：

```bash
cd CCometixLine-zh
git pull
cargo build --release
cp target/release/ccometixline ~/.claude/ccline/ccline
```

## 与上游同步

```bash
git remote add upstream https://github.com/Haleclipse/CCometixLine.git
git fetch upstream
git merge upstream/master
# 合并后重新检查新增文案是否需要翻译
```

本仓库已配置 `upstream` 指向官方仓库。

## 测试

```bash
cargo test --release   # 195 lib + 2 snapshots
```

集成快照（`tests/snapshots/`）已按中文渲染重新生成。注意：ratatui 测试后端中每个 CJK 宽字符后跟一个 U+0020 填充格，界面文本断言需写成 `"画 布"` 这种带空格形式。

## 许可证

MIT，同上游。汉化改动由 fork 维护，与上游无关。
