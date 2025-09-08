#[path = "01_basic_data_types.rs"]
mod basic_data_types;

fn main() {
    println!("=== Rust 基本数据类型学习 ===");
    
    // 调用所有演示函数
    basic_data_types::integers_demo();
    basic_data_types::floats_demo();
    basic_data_types::boolean_demo();
    basic_data_types::char_demo();
    basic_data_types::string_demo();
    basic_data_types::tuple_demo();
    basic_data_types::array_demo();
    
    println!("\n=== 学习完成！ ===");
}
