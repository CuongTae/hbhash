// main.rs

use std::path::Path;
use std::fs::File;
use std::io::Read; // 去掉了未使用的 {self, ...}
use hbhash::hash::sha256; 
use sha2::{Sha256, Digest}; 

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path_str = "test.txt";
    let path = Path::new(path_str);

    if !path.exists() {
        println!("检测到测试文件不存在，正在创建...");
        std::fs::write(path, "hello rust architecture")?;
    }

    println!("正在运行 hbhash (手搓版)...");
    
    let my_hash = match sha256(&path) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("❌ 手搓版运行失败: {}", e);
            std::process::exit(1);
        }
    };

    println!("正在运行 sha2 crate (官方版)...");
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 1024];
    
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    let official_result = hasher.finalize();
    let official_hash = format!("{:x}", official_result);

    // --- 修正后的打印部分 ---
    let separator = "=".repeat(40);
    println!("\n{}", separator); 
    println!("结果展示：");
    println!("【手搓版】: {}", my_hash);
    println!("【官方版】: {}", official_hash);
    println!("{}", separator);

    if my_hash == official_hash {
        println!("✅ 恭喜！结果完全一致！你的算法实现非常完美。");
    } else {
        println!("❌ 结果不匹配。");
        println!("架构师提醒：请检查 Padding 逻辑或初始魔数是否正确。");
        // 数学公式提示：
        // $$ H_{custom}(M) \neq H_{standard}(M) $$
    }

    Ok(())
}