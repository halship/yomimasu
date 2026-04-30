use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Args {
    /// 設定ファイルのパス
    #[arg(short, long)]
    pub config: Option<PathBuf>,
    /// 設定ファイルの作成
    #[arg(long)]
    pub create_config_file: bool,
}
