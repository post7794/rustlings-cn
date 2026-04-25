// 字符类型 (`char`)

fn main() {
    // 注意使用的是_单_引号，这与你之前看到的双引号不同。
    let my_first_initial = 'C';
    if my_first_initial.is_alphabetic() {
        println!("是字母！");
    } else if my_first_initial.is_numeric() {
        println!("是数字！");
    } else {
        println!("既不是字母也不是数字！");
    }

    // TODO: 参照上面的例子，在下面声明一个名为 `your_character` 的变量，
    // 填入你最喜欢的字符。
    // 试试字母、数字（用单引号）、特殊字符、其他语言的字符，甚至是表情符号 😉
    // let your_character = '';

    if your_character.is_alphabetic() {
        println!("是字母！");
    } else if your_character.is_numeric() {
        println!("是数字！");
    } else {
        println!("既不是字母也不是数字！");
    }
}
