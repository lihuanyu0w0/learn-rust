// 02_functions_and_control_flow.rs - Rust函数和控制流程

// 主函数，程序入口点
fn main() {
    println!("Rust函数和控制流程示例");
    
    // 调用函数
    greet();
    
    let sum = add(5, 3);
    println!("5 + 3 = {}", sum);
    
    // 调用有多个返回值的函数
    let (result, message) = calculate(10, 2);
    println!("计算结果: {}, 消息: {}", result, message);
    
    // 调用表达式风格的函数
    let double_value = double(42);
    println!("42的两倍是: {}", double_value);
    
    // 控制流程示例
    println!("\n条件语句:");
    let number = 7;
    if number < 5 {
        println!("数字小于5");
    } else if number > 5 && number < 10 {
        println!("数字在5到10之间");
    } else {
        println!("数字大于等于10");
    }
    
    // if作为表达式
    let condition = true;
    let value = if condition {
        5
    } else {
        10
    };
    println!("条件表达式的值: {}", value);
    
    // loop循环
    println!("\nloop循环:");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        println!("loop计数器: {}", counter);
        
        if counter == 3 {
            break counter * 2; // 跳出循环并返回值
        }
    };
    println!("loop循环的返回值: {}", result);
    
    // while循环
    println!("\nwhile循环:");
    let mut i = 0;
    while i < 5 {
        println!("while计数器: {}", i);
        i += 1;
    }
    
    // for循环
    println!("\nfor循环:");
    // 遍历范围
    for number in 1..6 {
        println!("范围循环: {}", number);
    }
    
    // 遍历数组
    let arr = [10, 20, 30, 40, 50];
    for item in arr.iter() {
        println!("数组元素: {}", item);
    }
    
    // 使用索引和值
    for (index, value) in arr.iter().enumerate() {
        println!("索引 {} 的值: {}", index, value);
    }
    
    // for循环反向迭代
    for number in (1..6).rev() {
        println!("反向循环: {}", number);
    }
    
    // match表达式
    println!("\nmatch表达式:");
    let color = "blue";
    match color {
        "red" => println!("红色"),
        "green" => println!("绿色"),
        "blue" => println!("蓝色"),
        _ => println!("其他颜色"), // 通配符模式
    }
    
    // match作为表达式
    let age = 20;
    let status = match age {
        0..=12 => "儿童",
        13..=19 => "青少年",
        20..=64 => "成年人",
        _ => "老年人",
    };
    println!("年龄状态: {}", status);
}

// 无参数无返回值的函数
fn greet() {
    println!("Hello, Rust!");
}

// 有参数有返回值的函数
// -> i32 表示返回类型为i32
fn add(x: i32, y: i32) -> i32 {
    // 在Rust中，函数的最后一个表达式的值会被自动作为返回值
    // 不需要使用return关键字，除非需要提前返回
    x + y
}

// 多返回值函数，使用元组返回多个值
fn calculate(x: i32, y: i32) -> (i32, String) {
    let result = x * y;
    let message = format!("{}乘以{}等于{}", x, y, result);
    (result, message)
}

// 表达式风格的函数
fn double(x: i32) -> i32 {
    x * 2 // 表达式作为返回值
}

/*
Rust函数和控制流程总结:

1. 函数定义:
   - 使用fn关键字
   - 参数必须声明类型
   - 返回类型可选，使用->指定
   - 最后一个表达式自动作为返回值

2. 控制流程:
   - if-else: 条件表达式，可作为表达式返回值
   - loop: 无限循环，可使用break跳出并返回值
   - while: 条件循环
   - for: 用于遍历集合或范围
   - match: 模式匹配，强大的控制流结构

3. 特殊语法:
   - 范围表示: a..b(不包含b), a..=b(包含b)
   - 反向迭代: .rev()
   - 枚举迭代: .enumerate()
*/