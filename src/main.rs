// fn main() {
//     println!("Hello, world!");
// }
// fn main() {
//     let name = "Rust 学习者"; // 定义一个不可变变量
//     let mut count = 1; // 定义一个可变变量 (mut)
//     println!("你好，{}！这是你运行的第 {} 次程序。", name, count);
//     count += 1; // 如果没有 mut，这一行会报错
//     println!("现在计数器变成了：{}", count);
// }
use rand::Rng; // 依然需要引入这个 trait
fn main() {
    // 1. 获取随机数生成器 (注意：新版建议用 rand::rng())
    let mut rng = rand::rng();

    // 2. 生成范围随机数：方法名改成了 random_range
    let random_number: i32 = rng.random_range(1..101);
    println!("🎉 你的随机数是: {}", random_number);

    // 3. 生成随机布尔值：方法名改成了 random()
    let random_bool: bool = rng.random();
    println!("🎲 今天的运气好吗？ {}", if random_bool { "好！" } else { "一般。" });
}
