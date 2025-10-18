// 07_packages_and_modules.rs - Rust包和模块系统

// 导入模块
mod front_of_house;
mod customer;
mod auth;

// 导入公共函数和类型
use front_of_house::hosting::add_to_waitlist;
use customer::Customer;
use auth::{login, Role};

fn main() {
    println!("Rust包和模块系统示例");
    
    // 1. 包、crate和模块的基本概念
    println!("\n1. 包、crate和模块的概念:");
    println!("- 包(Package): 一个项目，包含一个或多个crate");
    println!("- Crate: 一个编译单元，可以是二进制crate或库crate");
    println!("- 模块(Module): 在crate内部组织代码的方式");
    println!("- 路径(Path): 引用模块、函数或类型的方式");
    
    // 2. 模块的使用
    println!("\n2. 模块的使用:");
    
    // 使用完整路径调用函数
    front_of_house::hosting::greet_guest();
    
    // 使用导入的函数
    add_to_waitlist(5);
    
    // 3. 访问控制
    println!("\n3. 访问控制:");
    
    // 公共函数可以直接调用
    auth::check_credentials();
    
    // 私有函数不能直接调用
    // auth::validate_token(); // 取消注释会导致编译错误
    
    // 4. 使用pub关键字导出类型和函数
    println!("\n4. 使用pub导出:");
    let mut customer = Customer::new("张三".to_string(), "zhangsan@example.com".to_string());
    customer.update_email("newemail@example.com".to_string());
    println!("客户信息: {}, {}", customer.name, customer.get_email());
    
    // 5. 使用super关键字
    println!("\n5. 使用super关键字:");
    call_internal_functions();
    
    // 6. 使用as关键字重命名导入
    println!("\n6. 使用as关键字重命名:");
    use std::fmt::Result as FmtResult;
    println!("使用as重命名导入类型: FmtResult");
    
    // 7. 使用*通配符导入
    println!("\n7. 使用*通配符导入:");
    use std::collections::*;
    let mut vec = Vec::new();
    vec.push(1);
    let mut map = HashMap::new();
    map.insert("key", "value");
    println!("使用通配符导入: vec={:?}, map={:?}", vec, map);
    
    // 8. 嵌套路径导入
    println!("\n8. 嵌套路径导入:");
    use std::io::{self, Write};
    let mut output = io::stdout();
    write!(output, "嵌套路径导入示例").unwrap();
    
    // 9. 公开导入
    println!("\n9. 公开导入:");
    // 查看auth模块中的公开导入
    
    // 10. 枚举和结构体的访问控制
    println!("\n10. 枚举和结构体的访问控制:");
    
    // 使用公开的枚举变体
    let admin_role = Role::Admin;
    println!("角色权限级别: {}", admin_role.get_permission_level());
    
    // 调用登录函数
    let result = login("admin", "password123");
    println!("登录结果: {:?}", result);
    
    // 11. 模块的组织结构
    println!("\n11. 模块的组织结构:");
    println!("- 内联模块: 在同一个文件中使用mod定义");
    println!("- 文件模块: 每个模块对应一个文件或目录");
    println!("- 目录模块: 包含mod.rs文件的目录");
}

// 内部函数
fn call_internal_functions() {
    println!("调用内部函数...");
    // 这里可以调用同一模块中的其他函数
}

// 内联模块定义
mod front_of_house {
    // 嵌套模块
    pub mod hosting {
        // 公开函数
        pub fn add_to_waitlist(num: u32) {
            println!("添加 {} 人到等待列表", num);
            seat_at_table(); // 可以调用同一模块中的私有函数
        }
        
        pub fn greet_guest() {
            println!("欢迎光临!");
        }
        
        // 私有函数
        fn seat_at_table() {
            println!("安排座位");
        }
    }
    
    pub mod serving {
        pub fn take_order() {
            println!("点餐中...");
        }
        
        pub fn serve_food() {
            println!("上菜中...");
        }
    }
}

// 客户模块
mod customer {
    // 公开结构体
    pub struct Customer {
        // 公开字段
        pub name: String,
        // 私有字段
        email: String,
    }
    
    impl Customer {
        // 公开关联函数
        pub fn new(name: String, email: String) -> Customer {
            Customer {
                name,
                email,
            }
        }
        
        // 公开方法
        pub fn update_email(&mut self, new_email: String) {
            self.email = new_email;
            println!("邮箱已更新");
        }
        
        pub fn get_email(&self) -> &str {
            &self.email
        }
    }
}

// 认证模块
mod auth {
    // 从标准库导入
    use std::result::Result;
    
    // 公开枚举
    pub enum Role {
        Guest,
        User,
        Admin,
    }
    
    impl Role {
        // 公开方法
        pub fn get_permission_level(&self) -> u8 {
            match self {
                Role::Guest => 0,
                Role::User => 1,
                Role::Admin => 100,
            }
        }
    }
    
    // 公开函数
    pub fn login(username: &str, password: &str) -> Result<String, String> {
        validate_credentials(username, password)?;
        Ok(format!("欢迎回来，{}", username))
    }
    
    pub fn check_credentials() {
        println!("检查凭证...");
    }
    
    // 私有函数
    fn validate_credentials(username: &str, password: &str) -> Result<(), String> {
        if username.is_empty() || password.is_empty() {
            return Err("用户名或密码不能为空".to_string());
        }
        Ok(())
    }
    
    fn validate_token(token: &str) -> bool {
        !token.is_empty()
    }
    
    // 公开导入
    pub use std::time::{Duration, Instant};
}

/*
Rust包和模块系统总结:

1. 基本概念:
   - 包(Package): Cargo项目，包含Cargo.toml和一个或多个crate
   - Crate: 编译单元，可以是二进制或库
   - 模块(Module): 组织crate内部代码的方式
   - 路径(Path): 引用函数、类型或模块的方式

2. 模块定义:
   - 使用mod关键字定义模块
   - 可以是内联模块或文件/目录模块
   - 支持嵌套模块

3. 访问控制:
   - 默认所有内容都是私有的
   - 使用pub关键字使其公开
   - pub可以应用于模块、函数、结构体、枚举等
   - 对于结构体，字段默认是私有的
   - 对于枚举，变体默认是公有的

4. 导入和使用:
   - use关键字导入路径
   - 支持嵌套路径: use std::io::{self, Write};
   - 支持重命名: use std::io::Result as IoResult;
   - 支持通配符: use std::collections::*;

5. 路径类型:
   - 绝对路径: 从crate根开始
   - 相对路径: 从当前模块开始
   - 使用super关键字访问父模块

6. 模块组织:
   - 单文件模块: 在一个文件中定义所有模块
   - 多文件模块: 每个模块对应一个文件
   - 目录模块: 包含mod.rs文件的目录

Rust的模块系统提供了灵活的代码组织方式，同时通过严格的访问控制保证了代码的封装性和安全性。
*/