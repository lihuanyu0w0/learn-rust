// 03_ownership.rs - Rust所有权系统

fn main() {
    println!("Rust所有权系统示例");
    
    // 1. 所有权规则介绍
    println!("\n1. 所有权基本规则:");
    println!("- Rust中每个值都有一个称为其所有者的变量");
    println!("- 一次只能有一个所有者");
    println!("- 当所有者超出作用域时，该值会被丢弃");
    
    // 2. 变量作用域
    println!("\n2. 变量作用域:");
    {
        // s在这里还不存在
        let s = "hello"; // s进入作用域
        println!("s的值: {}", s); // 使用s
    } // s离开作用域，内存被释放
    // 此时s不再有效
    
    // 3. String类型与所有权
    println!("\n3. String类型与所有权转移:");
    // String类型是一个可变、可增长的文本类型
    let s1 = String::from("hello"); // s1拥有这个String
    println!("s1: {}", s1);
    
    // 所有权转移(移动)
    let s2 = s1; // s1的所有权转移给s2
    println!("s2: {}", s2);
    // println!("s1: {}", s1); // 取消注释会导致编译错误，因为s1不再拥有String
    
    // 4. 克隆(深拷贝)
    println!("\n4. 克隆(深拷贝):");
    let s3 = String::from("hello");
    let s4 = s3.clone(); // 复制String的内容到新的内存位置
    println!("s3: {}, s4: {}", s3, s4); // 两个都可以使用
    
    // 5. 标量类型的复制
    println!("\n5. 标量类型的复制:");
    let x = 5; // 标量类型
    let y = x; // 复制值，因为i32实现了Copy trait
    println!("x: {}, y: {}", x, y); // 两个都可以使用
    
    // 6. 所有权与函数
    println!("\n6. 所有权与函数:");
    let s = String::from("hello");
    println!("调用函数前的s: {}", s);
    
    // 传递给函数会转移所有权
    takes_ownership(s);
    // println!("调用函数后的s: {}", s); // 取消注释会导致编译错误
    
    let n = 5;
    println!("调用函数前的n: {}", n);
    makes_copy(n); // 传递标量类型，会复制
    println!("调用函数后的n: {}", n); // 仍然可以使用
    
    // 7. 函数返回值与所有权
    println!("\n7. 函数返回值与所有权:");
    let s1 = gives_ownership(); // gives_ownership返回的String所有权转移给s1
    println!("s1: {}", s1);
    
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2); // s2的所有权转移给函数，函数返回的String所有权转移给s3
    println!("s3: {}", s3);
    // println!("s2: {}", s2); // 取消注释会导致编译错误
    
    // 8. 引用与借用
    println!("\n8. 引用与借用:");
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // 创建s1的引用
    println!("'{}'的长度是{}", s1, len); // s1仍然有效
    
    // 9. 可变引用
    println!("\n9. 可变引用:");
    let mut s2 = String::from("hello");
    change(&mut s2); // 创建s2的可变引用
    println!("修改后的s2: {}", s2);
    
    // 10. 借用规则
    println!("\n10. 借用规则演示:");
    let mut s3 = String::from("hello");
    let r1 = &s3; // 不可变引用
    let r2 = &s3; // 可以有多个不可变引用
    println!("r1: {}, r2: {}", r1, r2);
    // let r3 = &mut s3; // 取消注释会导致编译错误，不能同时有不可变引用和可变引用
    
    // r1和r2作用域结束后，可以创建可变引用
    {}
    let r3 = &mut s3;
    println!("r3: {}", r3);
    // println!("r1: {}", r1); // 取消注释会导致编译错误
    
    // 11. 切片
    println!("\n11. 字符串切片:");
    let s = String::from("hello world");
    let hello = &s[0..5]; // 从索引0到5（不包含5）
    let world = &s[6..11]; // 从索引6到11（不包含11）
    println!("hello: {}, world: {}", hello, world);
    
    // 简化写法
    let slice1 = &s[..5]; // 等同于[0..5]
    let slice2 = &s[6..]; // 等同于[6..s.len()]
    let slice3 = &s[..]; // 等同于[0..s.len()]
    println!("切片简化写法: slice1={}, slice2={}, slice3={}", slice1, slice2, slice3);
    
    // 函数使用切片
    let word = first_word(&s);
    println!("字符串中的第一个单词: {}", word);
    
    // 12. 数组切片
    println!("\n12. 数组切片:");
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3]; // 数组切片，类型是&[i32]
    println!("数组切片: {:?}", slice);
}

// 函数获取所有权
fn takes_ownership(some_string: String) {
    println!("函数内部接收的字符串: {}", some_string);
    // some_string在这里离开作用域，被丢弃
}

// 函数接收标量类型，会复制
fn makes_copy(some_integer: i32) {
    println!("函数内部接收的整数: {}", some_integer);
    // some_integer离开作用域，但因为是Copy类型，不会有特殊操作
}

// 函数返回所有权
fn gives_ownership() -> String {
    let some_string = String::from("hello");
    some_string // 返回some_string，所有权转移给调用者
}

// 函数接收并返回所有权
fn takes_and_gives_back(a_string: String) -> String {
    a_string // 返回a_string，所有权转移给调用者
}

// 函数接收引用，不获取所有权（借用）
fn calculate_length(s: &String) -> usize {
    s.len() // 返回字符串长度
}

// 函数接收可变引用
fn change(some_string: &mut String) {
    some_string.push_str(", world"); // 修改引用指向的值
}

// 函数返回字符串切片
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes(); // 转换为字节数组
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' { // 找到空格
            return &s[0..i]; // 返回从开始到空格前的切片
        }
    }
    
    &s[..] // 如果没有空格，返回整个字符串的切片
}

/*
Rust所有权系统总结:

1. 所有权规则:
   - 每个值都有一个所有者
   - 一次只能有一个所有者
   - 当所有者超出作用域时，值被丢弃

2. 转移(移动)与克隆:
   - 赋值操作默认转移所有权
   - 使用.clone()方法进行深拷贝
   - 标量类型实现了Copy trait，会自动复制

3. 引用与借用:
   - &符号表示引用，不获取所有权
   - 借用规则:
     * 同一时间只能有一个可变引用，或多个不可变引用
     * 引用必须有效

4. 切片:
   - 引用集合的一部分，不获取所有权
   - 字符串切片: &str
   - 数组切片: &[T]

所有权系统是Rust内存安全的核心，无需垃圾收集器即可保证内存安全。
*/