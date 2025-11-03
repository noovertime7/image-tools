use crate::CmdExector;
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

mod compress;
mod convert;

#[derive(Debug, Parser)]
#[command(name = "image-tools", version, author, about, long_about = None)]
pub struct Opts {
    #[command(flatten)]
    pub common: CommonOpts,
    #[command(subcommand)]
    pub cmd: SubCommand,
}

/// 全局通用参数，比如输入/输出路径。
#[derive(Debug, Parser)]
pub struct CommonOpts {
    /// 输入文件（可选，默认从 stdin）
    #[arg(short, long, global = true)]
    pub input: Option<PathBuf>,

    /// 输出文件（可选，默认到 stdout）
    #[arg(short, long, global = true)]
    pub output: Option<PathBuf>,
}

#[derive(Debug, Parser)]
pub enum SubCommand {
    #[command(name = "convert", about = "convert images")]
    Convert(convert::ConvertOps),
}

impl CmdExector for SubCommand {
    fn execute(self) -> Result<()> {
        match self {
            SubCommand::Convert(cmd) => cmd.execute(),
        }
    }
}
