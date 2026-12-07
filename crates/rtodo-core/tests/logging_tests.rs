//! 日志配置与动态级别测试。

use std::str::FromStr;

use rtodo_core::config::BaseDirs;
use rtodo_core::logging::{self, LogConfig, LogFormat, LogLevel, RollingKind};
use rtodo_core::services::logging as logging_service;
use tempfile::TempDir;

#[test]
fn log_config_load_save_and_level_parse() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = BaseDirs::new(temp.path().join("config"), temp.path().join("local"));

    let loaded = logging_service::load_config(&base);
    assert_eq!(loaded, LogConfig::default());
    assert!(base.log_config_path().is_file(), "默认日志配置应落盘");

    let mut config = loaded;
    config.level = LogLevel::Debug;
    config.format = LogFormat::Json;
    config.rolling = RollingKind::Hourly;
    config.retention_days = 7;
    config.console = false;
    logging_service::save_config(&config, &base).expect("保存日志配置失败");

    let reloaded = logging_service::load_config(&base);
    assert_eq!(reloaded, config);

    assert_eq!(
        LogLevel::from_str("warn").expect("解析失败"),
        LogLevel::Warn
    );
    assert!(LogLevel::from_str("nope").is_err());
    assert_eq!(
        logging::resolve_log_dir(&required_log_dir("custom"), &base.default_log_dir()),
        std::path::PathBuf::from("custom")
    );
}

#[test]
fn logging_init_and_reload_level() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = BaseDirs::new(temp.path().join("config"), temp.path().join("local"));
    let config = LogConfig {
        console: false,
        file: true,
        ..LogConfig::default()
    };
    let (_guards, handle) = logging_service::init(&config, &base).expect("初始化日志失败");
    assert_eq!(handle.get_level(), LogLevel::Info);
    logging_service::set_level(&handle, LogLevel::Debug).expect("修改日志级别失败");
    assert_eq!(handle.get_level(), LogLevel::Debug);
    tracing::debug!("日志级别测试");
}

/// 构造带日志目录的配置，避免在断言中直接写长表达式。
fn required_log_dir(value: &str) -> LogConfig {
    LogConfig {
        log_dir: Some(value.to_string()),
        ..LogConfig::default()
    }
}
