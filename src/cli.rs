use clap::{Parser, Subcommand};

use crate::dev::DevCommand;

/// Rustlings 是一系列小练习，帮助你习惯 Rust 代码的编写和阅读
#[derive(Parser)]
#[command(version)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Command>,
    /// 禁止在 VS Code 或 Zellij 中自动打开当前文件。
    /// 忽略 `--edit-cmd`
    #[arg(long)]
    pub no_editor: bool,
    /// 通过运行 `EDIT_CMD EXERCISE_PATH` 来打开当前练习。
    /// 该命令不能阻塞（例如 `vim`）。
    /// 它应与另一个进程中的编辑器通信。
    /// `EDIT_CMD` 可以包含参数，如 `--edit-cmd "PROGRAM -x --arg1"`。
    /// 当前练习的路径由 Rustlings 作为最后一个参数添加。
    /// 在 VS Code 中 `--edit-cmd` 会被忽略。
    ///
    /// 示例：`--edit-cmd "code"`（在 VS Code 终端中运行时的默认行为）
    #[arg(long)]
    pub edit_cmd: Option<String>,
    /// 在 watch 模式下手动运行当前练习（使用 `r`）。
    /// 仅在 Rustlings 无法检测到练习文件更改时使用
    #[arg(long)]
    pub manual_run: bool,
}

#[derive(Subcommand)]
pub enum Command {
    /// 初始化 Rustlings 官方练习
    Init,
    /// 运行单个练习。
    /// 如果未指定练习名称，则运行下一个待完成的练习
    Run {
        /// 练习名称
        name: Option<String>,
    },
    /// 检查所有练习，将其标记为已完成或待完成
    CheckAll,
    /// 重置单个练习
    Reset {
        /// 练习名称
        name: String,
    },
    /// 显示提示。
    /// 如果未指定练习名称，则显示下一个待完成练习的提示
    Hint {
        /// 练习名称
        name: Option<String>,
    },
    /// 用于开发（社区）Rustlings 练习的命令
    #[command(subcommand)]
    Dev(DevCommand),
}
