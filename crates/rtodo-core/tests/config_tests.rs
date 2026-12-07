//! 配置与路径解析测试。

use std::fs;

use rtodo_core::config::{AppConfig, AppPaths, BaseDirs, CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY};
use tempfile::TempDir;

fn test_base(temp: &TempDir) -> BaseDirs {
    BaseDirs::new(temp.path().join("config"), temp.path().join("local"))
}

#[test]
fn config_load_save_roundtrip_persists_close_behavior() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = test_base(&temp);
    let path = base.config_path();

    let mut config = AppConfig::default();
    assert_eq!(config.close_behavior, "direct");
    config
        .update_close_behavior(CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY, &path)
        .expect("保存关闭行为失败");
    config.auto_launch = true;
    config.global_shortcut = Some("CmdOrCtrl+Shift+T".to_string());
    config.ui.theme = "dark".to_string();
    config.ui.language = "en-US".to_string();
    config.save(&path).expect("保存配置失败");

    let loaded = AppConfig::load(&path).expect("加载配置失败");
    assert_eq!(loaded.close_behavior, CLOSE_BEHAVIOR_MINIMIZE_TO_TRAY);
    assert!(loaded.minimizes_to_tray());
    assert!(loaded.auto_launch);
    assert_eq!(loaded.global_shortcut.as_deref(), Some("CmdOrCtrl+Shift+T"));
    assert_eq!(loaded.ui.theme, "dark");
    assert_eq!(loaded.ui.language, "en-US");
}

#[test]
fn close_behavior_validation_rejects_unknown_value() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = test_base(&temp);
    let path = base.config_path();
    let mut config = AppConfig::default();
    let error = config
        .update_close_behavior("explode", &path)
        .expect_err("未知关闭行为应失败");
    assert!(error.to_string().contains("未知关闭行为"));
    assert_eq!(config.close_behavior, "direct");
}

#[test]
fn data_path_without_database_falls_back_to_default() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = test_base(&temp);
    let default_data_dir = base.default_data_dir();
    let custom = temp.path().join("custom-data");
    fs::create_dir_all(&custom).expect("创建自定义目录失败");

    let config = AppConfig {
        data_path: Some(custom.to_string_lossy().to_string()),
        ..AppConfig::default()
    };

    let paths = AppPaths::resolve(&config, &base);
    assert_eq!(
        paths.data_dir, default_data_dir,
        "自定义目录没有 rtodo.db 时必须回退默认目录"
    );
    assert_eq!(paths.attachments_dir, default_data_dir.join("attachments"));
    assert_eq!(paths.config_path, base.config_path());
    assert_eq!(paths.log_dir, base.default_log_dir());
}

#[test]
fn data_path_with_database_is_used() {
    let temp = TempDir::new().expect("创建临时目录失败");
    let base = test_base(&temp);
    let custom = temp.path().join("custom.data");
    fs::create_dir_all(&custom).expect("创建自定义目录失败");
    fs::write(custom.join("rtodo.db"), b"placeholder").expect("创建数据库占位失败");

    let config = AppConfig {
        data_path: Some(custom.to_string_lossy().to_string()),
        ..AppConfig::default()
    };

    let paths = AppPaths::resolve(&config, &base);
    assert_eq!(paths.data_dir, custom);
    assert_eq!(paths.attachments_dir, custom.join("attachments"));
}
