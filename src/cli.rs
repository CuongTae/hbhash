// cli.rs

pub enum InputSource {
    File(std::path::PathBuf), 
    Stdin,           
}

pub fn get_input_source() -> InputSource {
    // 获取控制台输入
    // args() 返回一个迭代器, 因为next会改变迭代器本身，所以需要加mut才可以使用next方法
    let mut ori_args = std::env::args();
    // 跳过第一个参数
    ori_args.next();

    match ori_args.next() {
        Some(path_str) => {
            InputSource::File(std::path::PathBuf::from(path_str))
        }
        None => InputSource::Stdin,
    }

}
