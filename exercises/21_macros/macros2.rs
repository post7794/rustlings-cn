fn main() {
    my_macro!();
}

// TODO: 移动整个宏的定义来修复编译错误。
macro_rules! my_macro {
    () => {
        println!("看看我的宏！");
    };
}
