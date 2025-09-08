// Rust 基本数据类型学习示例
// 本文件演示了 Rust 中常用的基本数据类型及其使用方法

// 1. 整数类型演示
pub fn integers_demo() {
    println!("\n--- 整数类型 ---");

    // 有符号整数：i8, i16, i32, i64, i128, isize
    let signed_8: i8 = -128; // 8位有符号整数 (-128 到 127)
    let signed_16: i16 = -32768; // 16位有符号整数
    let signed_32: i32 = -100; // 32位有符号整数（默认整数类型）
    let signed_64: i64 = -1000; // 64位有符号整数
    let signed_size: isize = -50; // 指针大小的有符号整数

    // 无符号整数：u8, u16, u32, u64, u128, usize
    let unsigned_8: u8 = 255; // 8位无符号整数 (0 到 255)
    let unsigned_16: u16 = 65535; // 16位无符号整数
    let unsigned_32: u32 = 100; // 32位无符号整数
    let unsigned_64: u64 = 1000; // 64位无符号整数
    let unsigned_size: usize = 50; // 指针大小的无符号整数

    // 不同进制的表示方法
    let decimal = 98_222; // 十进制，可以用下划线分隔
    let hex = 0xff; // 十六进制
    let octal = 0o77; // 八进制
    let binary = 0b1111_0000; // 二进制
    let byte = b'A'; // 字节（仅限u8）

    println!(
        "有符号整数：i8={}, i16={}, i32={}, i64={}, isize={}",
        signed_8, signed_16, signed_32, signed_64, signed_size
    );
    println!(
        "无符号整数：u8={}, u16={}, u32={}, u64={}, usize={}",
        unsigned_8, unsigned_16, unsigned_32, unsigned_64, unsigned_size
    );
    println!(
        "不同进制：十进制={}, 十六进制={}, 八进制={}, 二进制={}, 字节={}",
        decimal, hex, octal, binary, byte
    );
}

// 2. 浮点数类型演示
pub fn floats_demo() {
    println!("\n--- 浮点数类型 ---");

    let float_32: f32 = 3.14159; // 32位浮点数（单精度）
    let float_64: f64 = 2.718281828; // 64位浮点数（双精度，默认浮点类型）

    // 科学计数法
    let scientific = 1.23e-4; // 0.000123
    let large_number = 1.5E+10; // 15000000000.0

    // 浮点数运算
    let addition = 5.0 + 3.2;
    let subtraction = 10.5 - 2.3;
    let multiplication = 4.0 * 2.5;
    let division = 9.6 / 3.2;

    println!("f32: {}, f64: {}", float_32, float_64);
    println!(
        "科学计数法: {} = 0.000123, {} = 15000000000.0",
        scientific, large_number
    );
    println!(
        "浮点运算: {}+{}={}, {}-{}={}, {}*{}={}, {}/{}={}",
        5.0, 3.2, addition, 10.5, 2.3, subtraction, 4.0, 2.5, multiplication, 9.6, 3.2, division
    );
}

// 3. 布尔类型演示
pub fn boolean_demo() {
    println!("\n--- 布尔类型 ---");

    let is_true: bool = true;
    let is_false: bool = false;

    // 逻辑运算
    let and_result = is_true && is_false; // 逻辑与
    let or_result = is_true || is_false; // 逻辑或
    let not_result = !is_true; // 逻辑非

    // 比较运算
    let equal = 5 == 5;
    let not_equal = 5 != 3;
    let greater = 10 > 5;
    let less_equal = 3 <= 5;

    println!("布尔值: true={}, false={}", is_true, is_false);
    println!(
        "逻辑运算: {} && {} = {}, {} || {} = {}, !{} = {}",
        is_true, is_false, and_result, is_true, is_false, or_result, is_true, not_result
    );
    println!(
        "比较运算: 5==5={}, 5!=3={}, 10>5={}, 3<=5={}",
        equal, not_equal, greater, less_equal
    );
}

// 4. 字符类型演示
pub fn char_demo() {
    println!("\n--- 字符类型 ---");

    let letter: char = 'A'; // ASCII字符
    let chinese: char = '中'; // 中文字符
    let emoji: char = '😀'; // 表情符号
    let heart: char = '♥'; // 特殊符号
    let escape: char = '\n'; // 转义字符

    // Unicode 标量值
    let unicode_char: char = '\u{1F680}'; // 🚀 火箭表情

    println!("字符类型 (char，4字节Unicode):");
    println!("英文字母: {}", letter);
    println!("中文字符: {}", chinese);
    println!("表情符号: {}", emoji);
    println!("特殊符号: {}", heart);
    println!("Unicode字符: {}", unicode_char);
    println!("字符 '{}' 的Unicode值: {}", letter, letter as u32);
    println!("转义字符: {}", escape);
}

// 5. 字符串类型演示
pub fn string_demo() {
    println!("\n--- 字符串类型 ---");

    // 字符串字面量 (&str)
    let string_literal: &str = "Hello, Rust!";
    let multiline_string = "这是第一行
这是第二行
这是第三行";

    // 原始字符串字面量（不转义）
    let raw_string = r"C:\Users\Name\Documents\file.txt";
    let raw_multiline = r#"
        这是一个原始字符串
        可以包含"双引号"
        不需要转义
    "#;

    // String 类型（可变字符串）
    let mut owned_string = String::from("可变字符串");
    owned_string.push_str("，可以修改");
    owned_string.push('!');

    // 字符串拼接
    let hello = "你好";
    let world = "世界";
    let greeting = format!("{}, {}!", hello, world);

    println!("字符串字面量: {}", string_literal);
    println!("多行字符串:\n{}", multiline_string);
    println!("原始字符串: {}", raw_string);
    println!("原始多行字符串: {}", raw_multiline.trim());
    println!("可变字符串: {}", owned_string);
    println!("字符串拼接: {}", greeting);
    println!("字符串长度: {} 字节", string_literal.len());
    println!("字符串字符数: {} 个字符", string_literal.chars().count());
}

// 6. 元组类型演示
pub fn tuple_demo() {
    println!("\n--- 元组类型 ---");

    // 不同类型的元组
    let mixed_tuple: (i32, f64, char, &str) = (42, 3.14, 'R', "Rust");
    let simple_tuple: (i32, i32) = (100, 200);
    let single_element: (i32,) = (42,); // 注意单元素元组需要逗号

    // 解构元组
    let (number, pi, letter, language) = mixed_tuple;

    // 通过索引访问元组元素
    let first = mixed_tuple.0;
    let second = mixed_tuple.1;

    // 嵌套元组
    let nested: ((i32, i32), (f64, f64)) = ((1, 2), (3.0, 4.0));

    // 空元组（单元类型）
    let unit: () = ();

    println!("混合类型元组: {:?}", mixed_tuple);
    println!("简单元组: {:?}", simple_tuple);
    println!("单元素元组: {:?}", single_element);
    println!(
        "解构元组: number={}, pi={}, letter={}, language={}",
        number, pi, letter, language
    );
    println!("索引访问: 第一个元素={}, 第二个元素={}", first, second);
    println!("嵌套元组: {:?}", nested);
    println!("空元组（单元类型）: {:?}", unit);
}

// 7. 数组类型演示
pub fn array_demo() {
    println!("\n--- 数组类型 ---");

    // 固定长度数组
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    let zeros: [i32; 10] = [0; 10]; // 创建10个0的数组
    let fruits: [&'static str; 3] = ["苹果", "香蕉", "橙子"]; // 字符串数组

    // 多维数组
    let matrix: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];

    // 数组访问
    let first_number = numbers[0];
    let last_fruit = fruits[fruits.len() - 1];

    // 数组切片
    let slice = &numbers[1..4]; // 获取索引1到3的切片
    let all_slice = &numbers[..]; // 整个数组的切片

    // 数组遍历
    print!("数组遍历（索引）: ");
    for i in 0..numbers.len() {
        print!("{} ", numbers[i]);
    }
    println!();

    print!("数组遍历（值）: ");
    for value in &numbers {
        print!("{} ", value);
    }
    println!();

    print!("数组遍历（索引和值）: ");
    for (index, value) in numbers.iter().enumerate() {
        print!("{}:{} ", index, value);
    }
    println!();

    println!("整数数组: {:?}", numbers);
    println!("零数组（前5个）: {:?}", &zeros[0..5]);
    println!("水果数组: {:?}", fruits);
    println!("二维数组: {:?}", matrix);
    println!("数组长度: {}", numbers.len());
    println!("第一个数字: {}, 最后一个水果: {}", first_number, last_fruit);
    println!("数组切片 [1..4]: {:?}", slice);
    println!("全数组切片: {:?}", all_slice);
}
