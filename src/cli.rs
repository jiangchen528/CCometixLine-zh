use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "ccline")]
#[command(version, about = "高性能 Claude Code 状态栏")]
pub struct Cli {
    /// 进入 TUI 配置模式
    #[arg(short = 'c', long = "config")]
    pub config: bool,

    /// 为 `subagentStatusLine` 渲染任务行（也会从输入中自动检测）
    #[arg(long)]
    pub subagent: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// 用当前配置渲染内置示例会话（或捕获的 JSON 文件）
    Preview(PreviewArgs),
    /// 立即检查 ccline 是否有新版本并显示升级方法
    Update,
    /// Claude Code 2.1.287+ 的配套 mod：安装、更新、移除或查看状态
    Mod {
        #[command(subcommand)]
        action: Option<ModAction>,
    },
    /// 刷新某个目录的 git 状态缓存（由渲染过程在后台启动）
    #[command(hide = true)]
    RefreshGit { dir: std::path::PathBuf },
    /// 检查 ccline 是否有新版本并记录结果（由渲染过程在后台启动）
    #[command(hide = true)]
    UpdateCheck,
    /// 运行 `cmd` 条目的命令并缓存其输出（由渲染过程在后台启动）
    #[command(hide = true)]
    RefreshCmd {
        #[arg(long)]
        cwd: Option<std::path::PathBuf>,
        #[arg(long)]
        session: Option<String>,
        #[arg(long)]
        timeout_ms: u64,
        #[arg(last = true)]
        run: String,
    },
}

#[derive(Subcommand, Debug, Clone, Copy)]
pub enum ModAction {
    /// 查看是否已安装以及是否为最新
    Status,
    /// 安装，或更新到最新
    Install,
    /// 移除
    Uninstall,
}

#[derive(Args, Debug)]
pub struct PreviewArgs {
    /// 场景名称，或状态栏 JSON 文件的路径
    #[arg(short, long, default_value = "normal")]
    pub scenario: String,

    /// 渲染所有内置场景
    #[arg(long)]
    pub all: bool,

    /// 列出内置场景
    #[arg(long)]
    pub list: bool,

    /// 用子代理行渲染示例后台任务
    #[arg(long)]
    pub subagent: bool,

    /// 可用列数（默认：$COLUMNS，否则 100）
    #[arg(short, long)]
    pub width: Option<usize>,

    /// 色深：auto、truecolor、256、16 或 none
    #[arg(long, default_value = "auto")]
    pub color: String,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
