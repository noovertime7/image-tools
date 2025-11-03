use clap::Parser;
use image_tools::{CmdExector, Opts};

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let opts = Opts::parse();
    opts.cmd.execute()?;

    Ok(())
}
