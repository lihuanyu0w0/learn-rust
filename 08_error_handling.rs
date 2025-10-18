// 08_error_handling.rs - Rust错误处理

// 导入必要的模块
use std::fs::File;
use std::io::{self, Read, Write};
use std::num::ParseIntError;

// 定义自定义错误类型
#[derive(Debug)]
enum CustomError {
    IoError(io::Error),
    ParseError(ParseIntError),
    InvalidInput(String),
}

// 为CustomError实现From trait，用于错误转换
impl From<io::Error> for CustomError {
    fn from(err: io::Error) -> Self {
        CustomError::IoError(err)
    }
}

impl From<ParseIntError> for CustomError {
    fn from(err: ParseIntError) -> Self {
        CustomError::ParseError(err)
    }
}

// 为CustomError实现Display trait
impl std::fmt::Display for CustomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CustomError::IoError(err) => write!(f, "IO错误: {}", err),
            CustomError::ParseError(err) => write!(f, "解析错误: {}", err),
            CustomError::InvalidInput(msg) => write!(f, "无效输入: {}", msg),
        }
    }
}

// 为CustomError实现Error trait
impl std::error::Error for CustomError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CustomError::IoError(err) => Some(err),
            CustomError::ParseError(err) => Some(err),
            CustomError::InvalidInput(_) => None,
        }
    }
}

fn main() {
    println!("Rust错误处理示例");
    
    // 1. panic! 宏
    println!("\n1. panic!宏:");
    println!("当程序遇到不可恢复的错误时使用panic!宏");
    // panic!("这是一个故意触发的panic"); // 取消注释会导致程序崩溃
    
    // 安全索引访问
    let v = vec![1, 2, 3];
    // v[100]; // 取消注释会导致panic，索引越界
    
    // 2. Result枚举
    println!("\n2. Result枚举:");
    // Result<T, E> 是一个枚举，有两个变体: Ok(T) 表示成功，Err(E) 表示错误
    
    let result = File::open("nonexistent_file.txt");
    match result {
        Ok(file) => println!("文件打开成功"),
        Err(error) => println!("文件打开失败: {}", error),
    }
    
    // 3. 传播错误
    println!("\n3. 传播错误:");
    // 示例1: 使用match传播错误
    match read_username_from_file() {
        Ok(username) => println!("用户名: {}", username),
        Err(e) => println!("读取用户名失败: {}", e),
    }
    
    // 示例2: 使用?操作符传播错误
    match read_username_shorter() {
        Ok(username) => println!("用户名(简化版): {}", username),
        Err(e) => println!("读取用户名失败: {}", e),
    }
    
    // 4. ?操作符的链式调用
    println!("\n4. ?操作符的链式调用:");
    match read_and_process_file() {
        Ok(content) => println!("处理后的内容: {}", content),
        Err(e) => println!("处理文件失败: {}", e),
    }
    
    // 5. 自定义错误类型
    println!("\n5. 自定义错误类型:");
    match process_input("abc") {
        Ok(result) => println!("处理结果: {}", result),
        Err(e) => {
            println!("处理失败: {}", e);
            // 打印错误源
            if let Some(source) = e.source() {
                println!("错误源: {}", source);
            }
        },
    }
    
    // 6. 错误转换
    println!("\n6. 错误转换:");
    match convert_error() {
        Ok(_) => println!("转换成功"),
        Err(e) => println!("转换失败: {}", e),
    }
    
    // 7. 错误处理策略
    println!("\n7. 错误处理策略:");
    
    // 7.1 直接忽略错误
    let _ = File::open("nonexistent_file.txt");
    println!("忽略错误继续执行");
    
    // 7.2 使用unwrap()
    // let file = File::open("nonexistent_file.txt").unwrap(); // 取消注释会导致panic
    
    // 7.3 使用expect()提供更详细的错误信息
    // let file = File::open("nonexistent_file.txt").expect("无法打开配置文件"); // 取消注释会导致panic
    
    // 7.4 适当处理错误
    match File::open("nonexistent_file.txt") {
        Ok(_) => println!("文件存在"),
        Err(_) => {
            println!("文件不存在，创建一个新文件");
            match File::create("new_file.txt") {
                Ok(_) => println!("新文件创建成功"),
                Err(e) => println!("创建文件失败: {}", e),
            }
        },
    }
    
    // 8. main函数中的错误处理
    println!("\n8. main函数中的错误处理:");
    println!("main函数可以返回Result<(), E>，当返回Err时，程序会打印错误信息并以非零状态码退出");
    
    // 9. 结合panic和Result
    println!("\n9. 结合panic和Result:");
    // 当我们确定Result是Ok时，可以使用unwrap()或expect()
    let valid_number = "42";
    let num: i32 = valid_number.parse().unwrap(); // 这里很安全，因为我们知道字符串是有效的数字
    println!("解析的数字: {}", num);
}

// 示例1: 使用match传播错误
fn read_username_from_file() -> Result<String, io::Error> {
    let f = File::open("username.txt");
    
    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e), // 传播错误
    };
    
    let mut s = String::new();
    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e), // 传播错误
    }
}

// 示例2: 使用?操作符传播错误
fn read_username_shorter() -> Result<String, io::Error> {
    let mut f = File::open("username.txt")?; // ?操作符自动处理错误传播
    let mut s = String::new();
    f.read_to_string(&mut s)?; // ?操作符自动处理错误传播
    Ok(s)
}

// 示例3: ?操作符的链式调用
fn read_and_process_file() -> Result<String, io::Error> {
    let mut s = String::new();
    
    // 链式调用
    File::open("data.txt")?
        .read_to_string(&mut s)?;
    
    // 处理内容
    Ok(s.to_uppercase())
}

// 示例4: 使用自定义错误类型
fn process_input(input: &str) -> Result<i32, CustomError> {
    // 验证输入
    if input.is_empty() {
        return Err(CustomError::InvalidInput("输入不能为空".to_string()));
    }
    
    // 解析输入
    // 自动将ParseIntError转换为CustomError
    let num: i32 = input.parse()?;
    
    // 验证范围
    if num < 0 {
        return Err(CustomError::InvalidInput("数字不能为负数".to_string()));
    }
    
    Ok(num * 2)
}

// 示例5: 错误转换
fn convert_error() -> Result<(), CustomError> {
    // 尝试打开文件，自动将io::Error转换为CustomError
    let file = File::open("config.txt")?;
    Ok(())
}

/*
Rust错误处理总结:

1. 错误类型:
   - 可恢复错误: 使用Result<T, E>枚举处理
   - 不可恢复错误: 使用panic!宏处理

2. Result枚举:
   - Ok(T): 表示操作成功，包含成功时的值
   - Err(E): 表示操作失败，包含错误信息
   - 常用方法: is_ok(), is_err(), unwrap(), expect(), map(), and_then()

3. 错误传播:
   - 使用match表达式手动传播
   - 使用?操作符自动传播（Rust 1.39+）
   - ?操作符只能在返回Result的函数中使用

4. 自定义错误类型:
   - 通常使用枚举定义，包含不同类型的错误
   - 实现std::error::Error trait以提供标准错误接口
   - 实现From trait以支持错误转换

5. 错误处理策略:
   - 适当处理错误: 使用match或if let
   - 快速失败: 使用unwrap()或expect()
   - 忽略错误: 使用let _ = 表达式
   - 自定义错误处理逻辑

6. main函数的错误处理:
   - main函数可以返回Result<(), E>
   - 当返回Err时，程序会打印错误信息并以非零状态码退出

Rust的错误处理设计鼓励显式处理错误，避免了空指针异常和未捕获的异常，提高了程序的健壮性。
通过区分可恢复错误和不可恢复错误，Rust提供了灵活而强大的错误处理机制。
*/