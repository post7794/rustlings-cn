// TODO: 添加一个或两个字符来修复编译错误。
#[rustfmt::skip]
macro_rules! my_macro {
    () => {
        println!("看看我的宏！");
    }
    ($val:expr) => {
        println!("看看这个其他宏: {}", $val);
    }
}

fn main() {
    my_macro!();
    my_macro!(7777);
}
