#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let optional_point = Some(Point { x: 100, y: 200 });

    // TODO: 通过在此 match 语句中添加内容来修复编译错误。
    match optional_point {
        Some(p) => println!("坐标是 {},{}", p.x, p.y),
        _ => panic!("没有匹配！"),
    }

    println!("{optional_point:?}"); // 不要修改这一行。
}
