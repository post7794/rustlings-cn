// TODO: 在不改变此函数的情况下修复 `main` 函数中的编译错误。
fn is_a_color_word(attempt: &str) -> bool {
    attempt == "green" || attempt == "blue" || attempt == "red"
}

fn main() {
    let word = String::from("green"); // 不要修改这一行。

    if is_a_color_word(word) {
        println!("这是我认识的颜色词！");
    } else {
        println!("那不是我认识的颜色词。");
    }
}
