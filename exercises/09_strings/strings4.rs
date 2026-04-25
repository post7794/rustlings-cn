// 调用此函数的地方应该替换为调用 `string_slice` 或 `string`。
fn placeholder() {}

fn string_slice(arg: &str) {
    println!("{arg}");
}

fn string(arg: String) {
    println!("{arg}");
}

// TODO: 这里有一堆值——有些是 `String`，有些是 `&str`。
// 你的任务是根据你认为每个值的类型，将 `placeholder(…)` 替换为
// `string_slice(…)` 或 `string(…)`。
fn main() {
    placeholder("blue");

    placeholder("red".to_string());

    placeholder(String::from("hi"));

    placeholder("rust is fun!".to_owned());

    placeholder("nice weather".into());

    placeholder(format!("Interpolation {}", "Station"));

    // 注意：这是字节索引，不是字符索引。
    // 字符索引可以通过 `s.chars().nth(INDEX)` 来实现。
    placeholder(&String::from("abc")[0..1]);

    placeholder("  hello there ".trim());

    placeholder("Happy Monday!".replace("Mon", "Tues"));

    placeholder("mY sHiFt KeY iS sTiCkY".to_lowercase());
}
