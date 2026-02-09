// hash.rs

use std::{fs::File, io::Read, path::Path};

use crate::err::HbHashError;

pub enum HashAlgo {
    Blake3,
    Sha256,
}

// 定义 sha256 结构体
struct Sha256Struct {
    state: [u32; 8],  // 最终输出的 8 个块，对应 256 位，64个字符
    buffer: [u8; 64], // 用于存放不足 64 字节的剩余数据
    cursor: usize,    // 记录是否存储到64B, 计数器
    total_len: u64,   // 原始文件总位数长度, 用于最后的数据块的长度记录填写
}

// sha256算法
pub fn sha256(path: &Path) -> Result<String, HbHashError> {
    // 1. 打开文件句柄
    // File::open(path) 只是在操作系统层面打开了一个文件句柄，还没有把数据读入内存
    let mut ori_file = File::open(path).map_err(|e| {
        HbHashError::Io(e, path.to_string_lossy().to_string())
    })?;

    // 2. 初始化哈希计算结构体
    // 调用我们写的 new()，初始化 8 个 state 魔数和计数器
    let mut hasher = Sha256Struct::new();

    // 3. 创建读文件用的 64KB 大缓冲区
    // 这是一个中转站：从磁盘读取大块数据存入这里，再分批喂给 hasher
    let mut read_buffer = vec![0u8; 64 * 1024];

    // 4. 进入读取循环
    loop {
        match ori_file.read(&mut read_buffer) {
            Ok(0) => {
                // 读到 0 表示读取到了文件末尾 (EOF)
                // 此时所有磁盘上的数据都已经通过 update 喂给了 hasher 的小 buffer 或处理掉了
                break;
            }
            // 以下 bytes_read 是read方法返回的实际读取到buffer的字节数B, 因为缓存区每一位都是 u8, 也就是 1 个 B
            Ok(bytes_read) => {
                // 定义的 read_buffer 总大小是 64KB, 但是并不是每一次都会读满这 64KB, 所以需要借助返回的 bytes_read 来获取读的内容
                let current_chunk = &read_buffer[..bytes_read];

                // 将读到的这一块数据喂给 hasher
                // hasher.update 内部会处理“攒够 64B 就更新状态”的逻辑
                hasher.update(current_chunk);
            }
            Err(err) => {
                return Err(HbHashError::Io(err, path.to_string_lossy().to_string()));
            }
        }
    }

    // 5. 所有的文件块都处理完了，进行最后的 Padding（补位）
    // 调用 finalize()。注意：这里会拿走 hasher 的所有权，计算完成后 hasher 会被销毁
    let final_hash = hasher.finalize();

    // 6. 返回最终计算出的 64 位十六进制字符串
    Ok(final_hash)
}

impl Sha256Struct {
    // 标准初始值，用于初始化初始 state 数组
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ], // 标准初始值
            buffer: [0u8; 64],
            cursor: 0,
            total_len: 0,
        }
    }

    // update 方法用于统计到满足64B，就调用 update_state 方法更新 state 数组
    fn update(&mut self, mut data: &[u8]) {
        // 传入的data最大的大小为 64KB
        // 一次性更新总长度, 以下计算步骤是: 获取传入的 u8 数组的元素的个数(最大值为 64 * 1024) * 8 = 总位数(b)
        self.total_len = self
            .total_len
            .wrapping_add((data.len() as u64).wrapping_mul(8));

        // 跨 64KB 时候cursor计数器可能没到64，所以需要先填满历史遗留
        if self.cursor != 0 {
            // 统计还需要多少字节才可以填充当前64B窗口
            let need = 64 - self.cursor;

            // 如果当前传入的不足以填充剩余的内容则退出
            if data.len() < need {
                // 还不够凑一块，直接缓存返回
                // 从cursor记录的下标开始存储传入的data到self.buffer，因为不够凑够一块，所以不用担心溢出问题
                self.buffer[self.cursor..self.cursor + data.len()].copy_from_slice(data);
                // 更新 cursor 记录到新的长度下标
                self.cursor += data.len();
                // 由于传入的数据不够了，所以在缓存存储data之后再退出，从而获得新的数据块
                return;
            }

            // 当传入的数据可以再 self.buffer 中凑满一块64B
            // copy_from_slice 可以把借用的切片数据拷贝进拥有所有权的数组/缓冲区，使切片内容写入正常的固定存储类型
            self.buffer[self.cursor..].copy_from_slice(&data[..need]);
            // 创建 block 防止出现借用的问题: 不可变借用和可变借用不能同时在一个对象上同一时间存在
            let block = self.buffer;
            self.update_state(&block);
            // 由于self.buffer装满后被消耗掉了，那么此时buffer中为空，所以更新cursor为0
            self.cursor = 0;
            // 把 data 中剩余的部分左移
            data = &data[need..];
        }

        // 没有历史遗留问题之后就继续从传入的data读取数据，尝试装满buffer
        // data.chunks_exact(64) 会把 data 切成“完整的 64B 块”迭代器 如果 data.len() < 64，这个迭代器就是空的 for chunk in chunks.by_ref() 在迭代器为空时直接跳过，循环体根本不会执行
        let mut chunks = data.chunks_exact(64);
        // by_ref() 返回可迭代的 &mut chunks（不 move 迭代器，后面还能用 remainder()）；&chunks 只是不可变引用，通常不能直接用于 for 迭代
        for chunk in chunks.by_ref() {
            // 将长度确定为 64 的切片 chunk 转换成 &[u8;64] 固定数组引用，方便传入 update_state
            let block: &[u8; 64] = chunk.try_into().unwrap();
            self.update_state(block);
        }

        // 尾巴：不足 64B 的剩余缓存起来
        let rem = chunks.remainder();
        if !rem.is_empty() {
            self.buffer[..rem.len()].copy_from_slice(rem);
            self.cursor = rem.len();
        }
    }

    fn update_state(&mut self, block: &[u8; 64]) {
        // SHA-256 的 64 个常数
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];

        let mut words = [0u32; 64];

        // 从原文件的64B转为16个字
        // 0-15装着从原文件转化过来的字
        for i in 0..16 {
            words[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }

        // 扩充到64个字为了后续64轮更新做铺垫
        let s0 = |x: u32| x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
        let s1 = |x: u32| x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10);

        for i in 16..64 {
            words[i] = s1(words[i - 2])
                .wrapping_add(words[i - 7])
                .wrapping_add(s0(words[i - 15]))
                .wrapping_add(words[i - 16]);
        }

        // 复制原来的状态数组的数据
        let mut a = self.state[0];
        let mut b = self.state[1];
        let mut c = self.state[2];
        let mut d = self.state[3];
        let mut e = self.state[4];
        let mut f = self.state[5];
        let mut g = self.state[6];
        let mut h = self.state[7];

        for i in 0..64 {
            // --- T1 相关逻辑 ---
            let ch = (e & f) ^ ((!e) & g);
            let sum1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h
                .wrapping_add(sum1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(words[i]);

            // --- T2 相关逻辑 (新增) ---
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let sum0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = sum0.wrapping_add(maj);

            // --- 变量轮转置换 (就像抢凳子游戏) ---
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1); // 这里的 d 需要加上 t1
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2); // 这里的 a 变成了 t1 + t2
        }

        // 将处理后的结果加回到原始状态数组 (模 2^32 加法)
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }

    fn finalize(mut self) -> String {
        // 记录原始长度
        // 使用 .to_be_bytes 就是转化为大端序存储到以 u8位 基本单元的buffer中
        let length_bytes = self.total_len.to_be_bytes();

        // 紧随其后写入结束字符 0x80
        self.buffer[self.cursor] = 0x80;
        self.cursor += 1;

        // 检查当前64B的窗口是否能放入8字节的长度信息
        if self.cursor > 56 {
            // 空间不足, 当前块剩余部分用 0 补全
            self.buffer[self.cursor..64].fill(0);
            let block = self.buffer;
            self.update_state(&block);
            self.cursor = 0;
        }

        // 在当前块（可能是老块也可能是新块）补 0 直到第 56 字节
        // 补零到 56
        self.buffer[self.cursor..56].fill(0);
        self.buffer[56..64].copy_from_slice(&length_bytes);

        let last_block = self.buffer;
        self.update_state(&last_block);

        self.state.iter().map(|&h| format!("{:08x}", h)).collect()
    }
}
