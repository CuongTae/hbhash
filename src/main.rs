use std::path::Path;
use std::fs::File;
use std::io::{self, Read};
use hbhash::hash::sha256; // 你的算法
use sha2::{Sha256, Digest}; // 官方标准算法

fn main() -> io::Result<()> {
    let path_str = "test.txt";
    let path = Path::new(path_str);

    // 1. 确保测试文件存在，如果不存在则创建一个
    if !path.exists() {
        std::fs::write(path, "hello")?;
    }

    // --- A. 运行你的手搓版本 ---
    println!("正在运行 hbhash (手搓版)...");
    let my_hash = match sha256(&path) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("手搓版运行失败: {}", e);
            return Ok(());
        }
    };

    // --- B. 运行官方标准版本 ---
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
    // 将官方结果转为 16 进制字符串
    let official_hash = format!("{:x}", official_result);

    // --- C. 终极对决：结果对比 ---
    println!("---------------------------------------");
    println!("结果展示：");
    println!("【手搓版】: {}", my_hash);
    println!("【官方版】: {}", official_hash);
    println!("---------------------------------------");

    if my_hash == official_hash {
        println!("✅ 恭喜！结果完全一致！你的 SHA-256 实现是正确的。");
    } else {
        println!("❌ 结果不匹配。算法逻辑中可能存在 Bug。");
        // 这里的数学等式如果不成立：
        // $H_{custom}(m) \neq H_{standard}(m)$
        // 通常问题出在 Padding 的 bit 长度或者大端序转换上。
    }

    Ok(())
}
