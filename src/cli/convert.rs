use crate::process_convert;
use crate::{CmdExector, CommonOpts};
use clap::Parser;
use log::info;

#[derive(Debug, Parser)]
pub struct ConvertOps {
    #[command(flatten)]
    pub common: CommonOpts,
}

impl CmdExector for ConvertOps {
    fn execute(self) -> anyhow::Result<()> {
        // 如果 Option 是 None，则返回 Err(anyhow!("..."))
        let input_path = self
            .common
            .input
            .clone()
            .ok_or_else(|| anyhow::anyhow!("请输入源图片路径"))?;

        let output_path = self
            .common
            .output
            .clone()
            .ok_or_else(|| anyhow::anyhow!("请输入目标图片路径"))?;

        info!("开始转化 {} 为 {}", input_path.display(),output_path.display());

        process_convert(input_path, output_path)?;
        Ok(())
    }
}
