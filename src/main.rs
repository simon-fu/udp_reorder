use clap::Parser;
use rand::seq::SliceRandom;
use rand::Rng;
use std::net::UdpSocket;
use std::time::Duration;

/// 一个简单的 UDP 乱序模拟工具
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 监听地址 (FFmpeg 推流到这里)
    #[arg(short = 'l', long, default_value = "127.0.0.1:4321")]
    listen: String,

    /// 目标地址 (媒体服务器地址)
    #[arg(short = 't', long, default_value = "127.0.0.1:1234")]
    target: String,

    /// 缓冲区大小 (值越小乱序范围越小，值越大延迟越大)
    #[arg(short = 'b', long, default_value_t = 3)]
    buffer: usize,

    /// 乱序触发概率 (0.0 - 1.0)
    #[arg(short = 'c', long, default_value_t = 0.3)]
    chance: f64,
}

fn main() -> std::io::Result<()> {
    // 解析命令行参数
    let args = Args::parse();

    // 1. 绑定监听端口
    let socket = UdpSocket::bind(&args.listen).expect("无法绑定监听地址");
    
    // 2. 设置 socket 发送超时
    socket.set_write_timeout(Some(Duration::from_millis(100)))?;

    println!("🚀 [UDP 乱序工具] 已启动");
    println!("📥 监听: {}", args.listen);
    println!("📤 转发: {}", args.target);
    println!("🎲 配置: 缓冲={}, 概率={}%\n", args.buffer, args.chance * 100.0);

    let mut buf = [0u8; 2048]; // UDP 包最大接收长度
    // 根据参数初始化缓冲区容量
    let mut packet_buffer: Vec<Vec<u8>> = Vec::with_capacity(args.buffer);
    let mut rng = rand::thread_rng();

    loop {
        // 3. 接收数据
        match socket.recv_from(&mut buf) {
            Ok((size, _source)) => {
                let packet = buf[..size].to_vec();
                packet_buffer.push(packet);

                // 4. 检查缓冲区是否已满 (使用命令行参数 args.buffer)
                if packet_buffer.len() >= args.buffer {
                    
                    // 决定是否执行乱序
                    if rng.gen_bool(args.chance) {
                         // 打印一个点表示触发了乱序，方便调试
                        // use std::io::{self, Write};
                        // print!("."); 
                        // io::stdout().flush().unwrap();
                        packet_buffer.shuffle(&mut rng);
                    }

                    // 5. 发送缓冲区数据
                    for pkt in &packet_buffer {
                        socket.send_to(pkt, &args.target).unwrap_or_else(|e| {
                            eprintln!("发送错误: {}", e);
                            0
                        });
                    }

                    packet_buffer.clear();
                }
            }
            Err(e) => {
                eprintln!("接收错误: {}", e);
            }
        }
    }
}
