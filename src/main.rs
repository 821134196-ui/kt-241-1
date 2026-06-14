use clap::Parser;
use std::sync::Arc;

use logpipe::cli::{Cli, Commands};
use logpipe::config::{AppConfig, build_pipeline, HotReloader};
use logpipe::model::LogEvent;
use logpipe::pipeline::{Pipeline, Stage, StageResult};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { ref pipeline } => {
            cmd_run(&cli, pipeline.as_deref()).await?;
        }
        Commands::Validate { config } => {
            cmd_validate(config.as_deref().or(cli.config.as_deref()))?;
        }
        Commands::Test {
            ref input,
            ref pipeline,
            show_stages,
        } => {
            cmd_test(&cli, input, pipeline.as_deref(), show_stages).await?;
        }
        Commands::List { all } => {
            cmd_list(all);
        }
    }

    Ok(())
}

async fn cmd_run(cli: &Cli, pipeline_name: Option<&str>) -> anyhow::Result<()> {
    let config_path = cli
        .config
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("请通过 --config 指定配置文件路径"))?;

    if cli.hot_reload {
        let reloader = Arc::new(HotReloader::new(config_path).with_interval(3000));
        reloader.load_initial().await?;
        eprintln!("[logpipe] 配置已加载，热重载已启用");

        let pipelines = reloader.pipelines();
        let handles = pipelines.read().await;
        let to_run: Vec<_> = handles
            .iter()
            .filter(|h| pipeline_name.map_or(true, |n| h.name == n))
            .collect();

        if to_run.is_empty() {
            return Err(anyhow::anyhow!(
                "未找到匹配的 pipeline: {:?}",
                pipeline_name
            ));
        }

        let pipeline = &to_run[0].pipeline;
        pipeline.run_once().await?;

        reloader.watch().await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(u64::MAX)).await;
    } else {
        let config = AppConfig::from_file(config_path)?;
        config.validate()?;

        let pipelines_config: Vec<_> = config
            .pipelines
            .iter()
            .filter(|p| pipeline_name.map_or(true, |n| p.name == n))
            .collect();

        if pipelines_config.is_empty() {
            return Err(anyhow::anyhow!(
                "未找到匹配的 pipeline: {:?}",
                pipeline_name
            ));
        }

        for pc in pipelines_config {
            eprintln!("[logpipe] 运行 pipeline: {}", pc.name);
            let pipeline = build_pipeline(pc)?;
            pipeline.run_once().await?;
        }
    }

    Ok(())
}

fn cmd_validate(config_path: Option<&str>) -> anyhow::Result<()> {
    let path = config_path
        .ok_or_else(|| anyhow::anyhow!("请通过 --config 或位置参数指定配置文件路径"))?;

    let config = AppConfig::from_file(path)?;
    match config.validate() {
        Ok(()) => {
            println!("✅ 配置文件验证通过");
            println!("   Pipelines 数量: {}", config.pipelines.len());
            for p in &config.pipelines {
                println!("   - {} (stages: {}, outputs: {})",
                    p.name,
                    p.stages.len(),
                    p.outputs.len()
                );
            }
            Ok(())
        }
        Err(e) => {
            println!("❌ 配置文件验证失败: {}", e);
            std::process::exit(1);
        }
    }
}

async fn cmd_test(
    cli: &Cli,
    input: &str,
    pipeline_name: Option<&str>,
    show_stages: bool,
) -> anyhow::Result<()> {
    let config_path = cli
        .config
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("请通过 --config 指定配置文件路径"))?;

    let config = AppConfig::from_file(config_path)?;
    config.validate()?;

    let pc = config
        .pipelines
        .iter()
        .find(|p| pipeline_name.map_or(true, |n| p.name == n))
        .ok_or_else(|| anyhow::anyhow!("未找到匹配的 pipeline"))?;

    let pipeline = build_pipeline(pc)?;

    let mut event = LogEvent::new();
    event.raw = Some(input.to_string());
    event.message = Some(input.to_string());

    println!("=== 输入 ===");
    println!("{}", serde_json::to_string_pretty(&event.to_json())?);
    println!();

    if show_stages {
        let mut current = event.clone();
        for (i, stage) in pipeline.stages().iter().enumerate() {
            println!("=== Stage {}: {} ===", i + 1, stage.name());
            match stage.process(current.clone()).await {
                StageResult::Pass(e) => {
                    println!("✅ 通过");
                    println!("{}", serde_json::to_string_pretty(&e.to_json())?);
                    current = e;
                }
                StageResult::Drop => {
                    println!("🗑️  已过滤 (DROP)");
                    return Ok(());
                }
                StageResult::Error(err) => {
                    println!("❌ 错误: {}", err);
                    return Ok(());
                }
            }
            println!();
        }

        println!("=== 最终输出 ===");
        println!("{}", serde_json::to_string_pretty(&current.to_json())?);
    } else {
        let result = pipeline.process_event(event).await;
        match result {
            Some(e) => {
                println!("=== 输出 ===");
                println!("{}", serde_json::to_string_pretty(&e.to_json())?);
            }
            None => {
                println!("日志已被过滤 (DROP)");
            }
        }
    }

    Ok(())
}

fn cmd_list(all: bool) {
    println!("=== logpipe 支持列表 ===");
    println!();

    println!("📝 输入格式:");
    println!("  - json        JSON 格式");
    println!("  - nginx       Nginx 访问日志");
    println!("  - apache      Apache 访问日志");
    println!("  - syslog      Syslog (RFC3164/RFC5424)");
    println!("  - custom      自定义正则");
    println!("  - auto        自动检测 (默认)");
    println!();

    if all {
        println!("🔒 脱敏规则:");
        println!("  - phone       手机号脱敏 (138****5678)");
        println!("  - id_card     身份证号脱敏 (110101********1234)");
        println!("  - email       邮箱脱敏 (te***@example.com)");
        println!("  - bank_card   银行卡号脱敏 (622202******1234)");
        println!("  - ip_address  IP 地址脱敏 (192.168.x.x)");
        println!("  - regex       自定义正则脱敏");
        println!("  - hash        哈希占位 (SHA256/MD5)");
        println!();

        println!("🔧 Stage 类型:");
        println!("  - parser                  格式解析");
        println!("  - field_mapper            字段映射");
        println!("  - timestamp_normalizer    时间戳标准化");
        println!("  - flatten                 嵌套 JSON 展平");
        println!("  - add_metadata            添加元数据");
        println!("  - masker                  脱敏处理");
        println!("  - level_filter            级别过滤");
        println!("  - field_filter            字段条件过滤");
        println!("  - sampler                 采样");
        println!("  - deduplicator            去重");
        println!();

        println!("📤 输出方式:");
        println!("  - stdout      标准输出");
        println!("  - file        文件输出");
        println!("  - http        HTTP 推送 (占位)");
        println!("  - kafka       Kafka (占位)");
        println!();
    }

    println!("💡 扩展说明:");
    println!("  - 新增脱敏规则: 实现 MaskRule trait，在 MaskerStage::new 中注册");
    println!("  - 新增 Stage: 实现 Stage trait，在 config::build_stage 中添加分支");
    println!("  - 新增 Parser: 实现 LogParser trait，在 FormatDetector 和 ParserStage 中注册");
    println!("  - 新增 Sink: 实现 Sink trait，在 config::build_sink 中添加分支");
}
