// 这家商店正在促销：如果价格是偶数，可以优惠 10 个 Rustbucks；
// 如果是奇数，则优惠 3 个 Rustbucks。
// 不用担心函数体的内容，我们目前只关注函数签名。

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: 修复函数签名。
fn sale_price(price: i64) -> {
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

fn main() {
    let original_price = 51;
    println!("你的促销价是 {}", sale_price(original_price));
}
