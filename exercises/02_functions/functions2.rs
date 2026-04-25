// TODO: 在冒号 `:` 后面添加参数 `num` 缺失的类型。
fn call_me(num:) {
    for i in 0..num {
        println!("叮！第 {} 通电话", i + 1);
    }
}

fn main() {
    call_me(3);
}
