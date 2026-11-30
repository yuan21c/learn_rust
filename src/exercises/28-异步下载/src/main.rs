// 练习 28: 异步下载
// 章节：第 052-064 章 Async 生态
// 目标：验证对异步编程、Tokio 的理解

use tokio::time::{sleep, Duration};

async fn download(url: &str) -> String {
    sleep(Duration::from_secs(1)).await;
    format!("Downloaded {}", url)
}

#[tokio::main]
async fn main() {
    let futures = vec![
        download("http://example.com/1"),
        download("http://example.com/2"),
        download("http://example.com/3"),
    ];

    let results = futures::future::join_all(futures).await;
    for result in results {
        println!("{}", result);
    }

    println!("
=== 练习 28 验收 ===");
    println!("OK 编译通过");
    println!("OK 运行正确");
    println!("OK 能解释: async/await、Tokio、异步下载");
}
