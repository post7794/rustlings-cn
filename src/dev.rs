use anyhow::{Context, Result, bail};
use clap::Subcommand;
use std::path::PathBuf;

mod check;
mod new;
mod update;

#[derive(Subcommand)]
pub enum DevCommand {
    /// 创建一个新的社区练习项目
    New {
        /// 项目路径
        path: PathBuf,
        /// 不在项目目录中初始化 Git 仓库
        #[arg(long)]
        no_git: bool,
    },
    /// 对练习运行检查
    Check {
        /// 要求每个练习都有解答
        #[arg(short, long)]
        require_solutions: bool,
    },
    /// 更新练习的 `Cargo.toml` 文件
    Update,
}

impl DevCommand {
    pub fn run(self) -> Result<()> {
        match self {
            Self::New { path, no_git } => {
                if cfg!(debug_assertions) {
                    bail!("在调试构建中已禁用");
                }

                new::new(&path, no_git).context(INIT_ERR)
            }
            Self::Check { require_solutions } => check::check(require_solutions),
            Self::Update => update::update(),
        }
    }
}

const INIT_ERR: &str = "初始化失败。
解决问题后，删除 `rustlings` 目录（如果已创建）然后重试";
