// 当结构体持有引用时，也需要标注生命周期。

// TODO: 修复结构体相关的编译错误。
struct Book {
    author: &str,
    title: &str,
}

fn main() {
    let book = Book {
        author: "George Orwell",
        title: "1984",
    };

    println!("{} by {}", book.title, book.author);
}
