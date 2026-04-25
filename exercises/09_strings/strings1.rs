// TODO: 在不改变函数签名的情况下修复编译错误。
fn current_favorite_color() -> String {
    "blue"
}

fn main() {
    let answer = current_favorite_color();
    println!("我现在最喜欢的颜色是 {answer}");
}
