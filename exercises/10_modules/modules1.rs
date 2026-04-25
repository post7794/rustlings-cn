// TODO: 修复关于调用私有函数的编译错误。
mod sausage_factory {
    // 不让此模块之外的任何人看到这个！
    fn get_secret_recipe() -> String {
        String::from("Ginger")
    }

    fn make_sausage() {
        get_secret_recipe();
        println!("香肠！");
    }
}

fn main() {
    sausage_factory::make_sausage();
}
