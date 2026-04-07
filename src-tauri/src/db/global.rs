// src/db/global.rs
use std::sync::{Arc, Mutex};
use once_cell::sync::OnceCell;
use rusqlite::Connection;

// 全局数据库连接
static GLOBAL_DB: OnceCell<Arc<Mutex<Connection>>> = OnceCell::new();

pub type SqliteResult<T> = Result<T, rusqlite::Error>;

/// 从 Arc 初始化（由 db/mod.rs 调用）
pub fn init_global_db_from_arc(conn: Arc<Mutex<Connection>>) {
    let _ = GLOBAL_DB.set(conn);
    println!("[Global] 全局数据库连接已设置（来自 Arc）");
}

/// 获取全局数据库连接
pub fn get_global_db() -> Option<Arc<Mutex<Connection>>> {
    GLOBAL_DB.get().cloned()
}

/// 检查是否已初始化
pub fn is_initialized() -> bool {
    GLOBAL_DB.get().is_some()
}

/// 便捷宏：with_db 模式
#[macro_export]
macro_rules! with_db {
    ($body:expr) => {
        {
            let db = $crate::db::global::get_global_db()
                .ok_or_else(|| "数据库未初始化".to_string())?;
            let conn = db.lock()
                .map_err(|e| format!("数据库锁获取失败: {}", e))?;
            $body(&*conn)
        }
    };
}

/// 便捷宏：with_db_mut 模式（需要可变连接）
#[macro_export]
macro_rules! with_db_mut {
    ($body:expr) => {
        {
            let db = $crate::db::global::get()
                .ok_or_else(|| "数据库未初始化".to_string())?;
            let mut conn = db.lock()
                .map_err(|e| format!("数据库锁获取失败: {}", e))?;
            $body(&mut *conn)
        }
    };
}