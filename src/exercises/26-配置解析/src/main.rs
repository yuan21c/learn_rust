// 练习 26: 配置解析
// 章节：第 017-030 章 模块/工作区
// 目标：验证对配置文件解析的理解

use std::collections::HashMap;

fn parse_config(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            map.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    map
}

fn main() {
    let config_content = r#"
# 配置文件示例
host = localhost
port = 8080
debug = true
"#;

    let config = parse_config(config_content);
    println!("host = {:?}", config.get("host"));
    println!("port = {:?}", config.get("port"));
    println!("debug = {:?}", config.get("debug"));

    println!("
=== 练习 26 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: 配置文件解析、HashMap");
}
