// main.rs

use std::fs::File;

use hbhash::{cli, err::HbHashError, hash};

fn main() {
    // 获取控制台输入
    let source = cli::get_input_source();

    // 根据意图调用方法
    let result = match source {
        cli::InputSource::File(path) => {
            // 打开文件获取文件句柄
            File::open(&path)
                .map_err(|err| HbHashError::Io(err, path.to_string_lossy().to_string()))
                .and_then(|file| hash::sha256(file))
        }
        cli::InputSource::Stdin => {
            hash::sha256(std::io::stdin())
        }
    };

    match result {
        Ok(h) => println!("Sha256: {}", h),
        Err(e) => eprintln!("错误: {}", e),
    }
}