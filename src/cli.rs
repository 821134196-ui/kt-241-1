use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(name = "logpipe", version, about = "日志格式转换与脱敏管道 CLI 工具", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true, help = "配置文件路径")]
    pub config: Option<String>,

    #[arg(short = 'r', long, global = true, help = "启用热重载")]
    pub hot_reload: bool,

    #[arg(short, long, global = true, help = "详细输出")]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "运行 pipeline")]
    Run {
        #[arg(short, long, help = "指定运行的 pipeline 名称")]
        pipeline: Option<String>,
    },

    #[command(about = "验证配置文件")]
    Validate {
        #[arg(help = "配置文件路径")]
        config: Option<String>,
    },

    #[command(about = "测试单条日志")]
    Test {
        #[arg(help = "日志内容")]
        input: String,

        #[arg(short, long, help = "指定 pipeline 名称")]
        pipeline: Option<String>,

        #[arg(short, long, help = "显示每个 stage 的处理结果")]
        show_stages: bool,
    },

    #[command(about = "列出支持的格式和规则")]
    List {
        #[arg(short, long, help = "列出所有内容")]
        all: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub stage: String,
    pub input: String,
    pub output: Option<String>,
    pub dropped: bool,
    pub error: Option<String>,
}
