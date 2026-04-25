// 在编译时，Rust 需要知道一个类型占用多少空间。这对递归类型来说是个问题，
// 因为一个值的一部分可以是同类型的另一个值。为了解决这个问题，我们可以
// 使用 `Box`——一种用于在堆上存储数据的智能指针，它还允许我们包装递归类型。
//
// 我们在本练习中实现的递归类型是 "cons list"，一种在函数式编程语言中常见
// 的数据结构。cons 列表中的每个元素包含两部分：当前元素的值和下一个元素。
// 最后一个元素是一个名为 `Nil` 的值。

// TODO: 在枚举定义中使用 `Box` 使代码能够编译。
#[derive(PartialEq, Debug)]
enum List {
    Cons(i32, List),
    Nil,
}

// TODO: 创建一个空的 cons 列表。
fn create_empty_list() -> List {
    todo!()
}

// TODO: 创建一个非空的 cons 列表。
fn create_non_empty_list() -> List {
    todo!()
}

fn main() {
    println!("这是一个空的 cons 列表: {:?}", create_empty_list());
    println!(
        "这是一个非空的 cons 列表: {:?}",
        create_non_empty_list(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_empty_list() {
        assert_eq!(create_empty_list(), List::Nil);
    }

    #[test]
    fn test_create_non_empty_list() {
        assert_ne!(create_empty_list(), create_non_empty_list());
    }
}
