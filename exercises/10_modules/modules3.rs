// 你可以使用 `use` 关键字将任何模块中的路径引入作用域，尤其是标准库中的模块。

// TODO: 将 `std::time` 模块中的 `SystemTime` 和 `UNIX_EPOCH` 引入作用域。
// 如果你能用一行代码完成，那就更好了！
// use ???;

fn main() {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => println!("1970-01-01 00:00:00 UTC 已经过去了 {} 秒！", n.as_secs()),
        Err(_) => panic!("SystemTime 在 UNIX EPOCH 之前！"),
    }
}
