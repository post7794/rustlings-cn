struct Rectangle {
    width: i32,
    height: i32,
}

impl Rectangle {
    // 不要修改这个函数。
    fn new(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            // 在这里返回 `Result` 会更好。但我们想学习如何测试可能发生 panic 的函数。
            panic!("Rectangle width and height must be positive");
        }

        Rectangle { width, height }
    }
}

fn main() {
    // 你可以在这里进行实验（可选）。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_width_and_height() {
        // TODO: 这个测试应该检查矩形的尺寸是否与传给构造函数的值一致。
        let rect = Rectangle::new(10, 20);
        assert_eq!(todo!(), 10); // 检查宽度
        assert_eq!(todo!(), 20); // 检查高度
    }

    // TODO: 这个测试应该检查当尝试创建宽度为负数的矩形时程序是否会 panic。
    #[test]
    fn negative_width() {
        let _rect = Rectangle::new(-10, 10);
    }

    // TODO: 这个测试应该检查当尝试创建高度为负数的矩形时程序是否会 panic。
    #[test]
    fn negative_height() {
        let _rect = Rectangle::new(10, -10);
    }
}
