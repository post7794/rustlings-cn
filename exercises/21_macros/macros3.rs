// TODO: 在不将宏定义移出此模块的情况下修复编译错误。
mod macros {
    macro_rules! my_macro {
        () => {
            println!("看看我的宏！");
        };
    }
}

fn main() {
    my_macro!();
}
