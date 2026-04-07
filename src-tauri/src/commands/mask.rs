// src/commands/mask.rs（新建文件）

use tauri::command;
use crate::models::mask::*;
use crate::db::mask::MaskDb;
use crate::db::get_db;
use crate::models::ApiResponse;
use chrono::Utc;

#[command]
pub fn get_masks_by_node_cmd(node_id: i64) -> ApiResponse<Vec<Mask>> {
    println!("[Command] get_masks_by_node_cmd: node_id={}", node_id);

    let db = match get_db() {
        Ok(db) => db,
        Err(e) => return ApiResponse::error(format!("数据库获取失败: {}", e)),
    };

    let conn = match db.lock() {
        Ok(conn) => conn,
        Err(e) => return ApiResponse::error(format!("数据库锁失败: {}", e)),
    };

    match MaskDb::get_masks_by_node(&conn, node_id) {
        Ok(masks) => {
            println!("[Success] 获取 {} 个遮罩", masks.len());
            ApiResponse::success(masks)
        }
        Err(e) => {
            eprintln!("[Error] 获取遮罩失败: {}", e);
            ApiResponse::error(format!("获取遮罩失败: {}", e))
        }
    }
}

#[command]
pub fn save_masks_cmd(request: SaveMasksRequest) -> ApiResponse<()> {
    println!("[Command] save_masks_cmd: node_id={}, masks_count={}",
             request.node_id, request.masks.len());

    let db = match get_db() {
        Ok(db) => db,
        Err(e) => return ApiResponse::error(format!("数据库获取失败: {}", e)),
    };

    let mut conn = match db.lock() {
        Ok(conn) => conn,
        Err(e) => return ApiResponse::error(format!("数据库锁失败: {}", e)),
    };

    // 转换前端数据为模型
    let masks: Vec<Mask> = request.masks.into_iter().map(|m| {
        let now = Utc::now();
        Mask {
            id: m.id,
            node_id: request.node_id,
            x: m.x,
            y: m.y,
            width: m.width,
            height: m.height,
            color: m.color.into(),
            text: m.text,
            revealed: m.revealed,
            created_at: m.created_at
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or(now),
            updated_at: now,
        }
    }).collect();

    match MaskDb::save_masks(&mut conn, request.node_id, &masks) {
        Ok(()) => {
            println!("[Success] 保存 {} 个遮罩", masks.len());
            ApiResponse::success(())
        }
        Err(e) => {
            eprintln!("[Error] 保存遮罩失败: {}", e);
            ApiResponse::error(format!("保存遮罩失败: {}", e))
        }
    }
}

#[command]
pub fn delete_mask_cmd(mask_id: String) -> ApiResponse<usize> {
    println!("[Command] delete_mask_cmd: mask_id={}", mask_id);

    let db = match get_db() {
        Ok(db) => db,
        Err(e) => return ApiResponse::error(format!("数据库获取失败: {}", e)),
    };

    let conn = match db.lock() {
        Ok(conn) => conn,
        Err(e) => return ApiResponse::error(format!("数据库锁失败: {}", e)),
    };

    match MaskDb::delete_mask(&conn, &mask_id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => ApiResponse::error(format!("删除遮罩失败: {}", e)),
    }
}