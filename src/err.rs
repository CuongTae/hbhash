// err.rs

use std::fmt;

#[derive(Debug)]
pub enum HbHashError {
    // 类别1：I/O 错误（比如文件不存在）
    Io(std::io::Error, String),
    // 类别2：不支持的算法（比如用户输入了 md5）
    UnsupportedAlgorithm(String),
    // ReadError 读取错误
    ReadError(std::io::Error)
}

// 实现显示特质
impl fmt::Display for HbHashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HbHashError::Io(err, path) => {
                match err.kind() {
                    std::io::ErrorKind::NotFound => {
                        write!(f, "请检查输入的文件 {} 是否存在", path)
                    }
                    std::io::ErrorKind::PermissionDenied => {
                        write!(f, "请检查是否有文件 {} 的读取权限", path)
                    }
                    _ => {
                        write!(f, "文件 {} 发生未知 I/O 错误: {}", path, err)
                    }
                }
            }
            HbHashError::UnsupportedAlgorithm(algo) => {
                write!(f, "暂不支持 {} 算法", algo)
            }
            HbHashError::ReadError(err) => {
                write!(f, "读取传入的Reader错误: {}", err)
            }
        }
    }
}
// 告诉 Rust：HbHashError 已经满足了作为“官方错误”的所有条件 -> 注册为错误
impl std::error::Error for HbHashError {}