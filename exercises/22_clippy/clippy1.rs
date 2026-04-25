// Clippy 工具是一组用于分析代码的 lint 集合，帮助你发现常见错误并改进 Rust 代码。
//
// 在这些练习中，当存在 Clippy 警告时代码将无法编译。
// 查看 Clippy 输出中的建议来解决练习。

fn main() {
    // TODO: 修复此行中的 Clippy 警告。
    let pi = 3.14;
    let radius: f32 = 5.0;

    let area = pi * radius.powi(2);

    println!("半径为 {radius:.2} 的圆的面积是 {area:.5}");
}
