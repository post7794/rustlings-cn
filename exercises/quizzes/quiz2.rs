// 这是以下章节的小测验：
// - 字符串
// - 向量
// - 移动语义
// - 模块
// - 枚举
//
// 让我们以函数的形式构建一个小机器。作为输入，我们将给出一个字符串和命令的列表。
// 这些命令决定将对字符串应用什么操作。它可以是：
// - 将字符串转为大写
// - 去除字符串两端空白
// - 在字符串末尾追加 "bar" 指定次数
//
// 具体形式如下：
// - 输入是一个包含二元元组的向量，第一个元素是字符串，第二个元素是命令。
// - 输出是一个字符串向量。

enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

mod my_module {
    use super::Command;

    // TODO: 按上面的描述完成此函数。
    // pub fn transformer(input: ???) -> ??? { ??? }
}

fn main() {
    // 你可以在这里进行实验（可选）。
}

#[cfg(test)]
mod tests {
    // TODO: 我们需要导入什么才能在作用域中使用 `transformer`？
    // use ???;
    use super::Command;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];
        let output = transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
