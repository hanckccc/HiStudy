#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use models::pomodoro::*;
use once_cell::sync::Lazy;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;
mod commands;
mod db;
mod document;
mod models;
mod services;

use crate::models::plan_extensions::PlanBusinessData;
use commands::pomodoro::*;
use db::get_plan_by_ref_id;
use dirs::data_dir;
use models::ApiResponse;
use models::*;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use crate::commands::mask::{delete_mask_cmd, get_masks_by_node_cmd, save_masks_cmd};
use crate::commands::memory::*;
use crate::commands::rag;
use crate::commands::rag::init_rag_service;
// ==================== 计划模板命令 ====================

#[tauri::command]
fn get_templates_cmd() -> ApiResponse<Vec<PlanTemplate>> {
    println!("[Command] get_templates_cmd");
    match db::get_templates() {
        Ok(templates) => ApiResponse::success(templates),
        Err(e) => {
            eprintln!("[Error] 获取计划模板失败: {:?}", e);
            ApiResponse::error(format!("获取计划模板失败: {}", e))
        }
    }
}

#[tauri::command]
fn get_template_cmd(id: i64) -> ApiResponse<PlanTemplate> {
    match db::get_template_by_id(id) {
        Ok(Some(template)) => ApiResponse::success(template),
        Ok(None) => ApiResponse::error("计划不存在".to_string()),
        Err(e) => ApiResponse::error(format!("查询失败: {}", e)),
    }
}

#[tauri::command]
fn create_template_cmd(template: PlanTemplate) -> ApiResponse<i64> {
    println!("[Command] create_template_cmd: {:?}", template);
    match db::create_template(template) {
        Ok(id) => ApiResponse::success(id),
        Err(e) => {
            eprintln!("[Error] 创建计划模板失败: {:?}", e);
            ApiResponse::error(format!("创建计划模板失败: {}", e))
        }
    }
}

#[tauri::command]
fn update_template_cmd(request: UpdateTemplateRequest) -> ApiResponse<usize> {
    println!("[Command] update_template_cmd: id={}", request.id);

    // 1. 更新 plans 表
    let plan_rows = match db::update_template(request.id, request.template.clone()) {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("[Error] 更新计划模板失败: {:?}", e);
            return ApiResponse::error(format!("更新计划模板失败: {}", e));
        }
    };

    // 2. 同步更新 tree_nodes 的 business_data
    let business_data = match serde_json::to_value(&request.template) {
        Ok(json) => json,
        Err(e) => {
            eprintln!("[Error] 序列化模板数据失败: {:?}", e);
            return ApiResponse::success(plan_rows);
        }
    };

    match db::update_tree_node_by_ref_id(request.id, business_data) {
        Ok(node_rows) => {
            println!("[Success] 同步更新 tree_nodes 影响行数: {}", node_rows);
        }
        Err(e) => {
            eprintln!("[Warning] 同步更新 tree_nodes 失败: {:?}", e);
        }
    };

    ApiResponse::success(plan_rows)
}

#[tauri::command]
fn delete_template_cmd(id: i64) -> ApiResponse<usize> {
    println!("[Command] delete_template_cmd: id={}", id);
    match db::delete_template(id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 删除计划模板失败: {:?}", e);
            ApiResponse::error(format!("删除计划模板失败: {}", e))
        }
    }
}

// ==================== 学习记录命令 ====================

#[tauri::command]
fn get_studies_cmd() -> ApiResponse<Vec<Study>> {
    println!("[Command] get_studies_cmd");
    match db::get_studies() {
        Ok(studies) => ApiResponse::success(studies),
        Err(e) => {
            eprintln!("[Error] 获取学习记录失败: {:?}", e);
            ApiResponse::error(format!("获取学习记录失败: {}", e))
        }
    }
}

#[tauri::command]
fn create_study_cmd(study: Study) -> ApiResponse<i64> {
    println!("[Command] create_study_cmd: {:?}", study);
    match db::create_study(study) {
        Ok(id) => ApiResponse::success(id),
        Err(e) => {
            eprintln!("[Error] 创建学习记录失败: {:?}", e);
            ApiResponse::error(format!("创建学习记录失败: {}", e))
        }
    }
}

#[tauri::command]
fn delete_study_cmd(id: i64) -> ApiResponse<usize> {
    println!("[Command] delete_study_cmd: id={}", id);
    match db::delete_study(id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 删除学习记录失败: {:?}", e);
            ApiResponse::error(format!("删除学习记录失败: {}", e))
        }
    }
}

// ==================== 知识树节点命令 ====================

#[tauri::command]
fn get_tree_nodes_cmd() -> ApiResponse<Vec<TreeNode>> {
    println!("[Command] get_tree_nodes_cmd");
    match db::get_tree_nodes() {
        Ok(nodes) => ApiResponse::success(nodes),
        Err(e) => {
            eprintln!("[Error] 获取知识树节点失败: {:?}", e);
            ApiResponse::error(format!("获取知识树节点失败: {}", e))
        }
    }
}

#[tauri::command]
fn get_tree_node_cmd(id: i64) -> ApiResponse<TreeNode> {
    println!("[Command] get_tree_node_cmd: id={}", id);
    match db::get_tree_node(id) {
        Ok(node) => ApiResponse::success(node),
        Err(e) => {
            eprintln!("[Error] 获取知识树节点失败: {:?}", e);
            ApiResponse::error(format!("获取知识树节点失败: {}", e))
        }
    }
}

/// 创建知识树节点 - 使用新的类型安全设计
#[tauri::command]
fn create_tree_node_cmd(request: CreateTreeNodeRequest) -> ApiResponse<CreateNodeResult> {
    println!("[Command] create_tree_node_cmd: {:?}", request);

    match db::create_tree_node(request) {
        Ok(result) => {
            println!(
                "[Success] 节点创建成功: id={}, type={}",
                result.id, result.node_type
            );
            ApiResponse::success(result)
        }
        Err(e) => {
            eprintln!("[Error] 创建知识树节点失败: {}", e);
            ApiResponse::error(format!("创建失败: {}", e))
        }
    }
}

#[tauri::command]
fn update_tree_node_cmd(id: i64, request: UpdateTreeNodeRequest) -> ApiResponse<usize> {
    println!("[Command] update_tree_node_cmd: id={}", id);
    match db::update_tree_node(id, request) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 更新知识树节点失败: {:?}", e);
            ApiResponse::error(format!("更新知识树节点失败: {}", e))
        }
    }
}

#[tauri::command]
fn update_tree_node_business_data_cmd(
    id: i64,
    business_data: serde_json::Value,
) -> ApiResponse<usize> {
    println!("[Command] update_tree_node_business_data_cmd: id={}", id);
    match db::update_tree_node_business_data(id, business_data) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 更新节点业务数据失败: {:?}", e);
            ApiResponse::error(format!("更新节点业务数据失败: {}", e))
        }
    }
}

#[tauri::command]
fn delete_tree_node_cmd(id: i64) -> ApiResponse<usize> {
    println!("[Command] delete_tree_node_cmd: id={}", id);
    match db::delete_tree_node(id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 删除知识树节点失败: {:?}", e);
            ApiResponse::error(format!("删除知识树节点失败: {}", e))
        }
    }
}

#[tauri::command]
fn move_tree_node_cmd(id: i64, parent_id: Option<i64>) -> ApiResponse<usize> {
    println!(
        "[Command] move_tree_node_cmd: id={}, parent_id={:?}",
        id, parent_id
    );
    match db::move_tree_node(id, parent_id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 移动知识树节点失败: {:?}", e);
            ApiResponse::error(format!("移动知识树节点失败: {}", e))
        }
    }
}

// ==================== 计划查询命令 ====================

#[tauri::command]
fn get_plan_by_ref_id_cmd(ref_id: i64) -> ApiResponse<PlanTemplate> {
    match db::get_plan_by_ref_id(ref_id) {
        Ok(Some(template)) => ApiResponse::success(template),
        Ok(None) => ApiResponse::error("计划不存在".to_string()),
        Err(e) => ApiResponse::error(format!("查询失败: {}", e)),
    }
}

// ==================== 文档处理命令 ====================

#[tauri::command]
fn generate_document_cmd(
    request: document::GenerateDocumentRequest,
) -> ApiResponse<document::DocumentResponse> {
    println!("[Command] generate_document_cmd: format={}", request.format);

    match document::generate_document(&request) {
        Ok(bytes) => {
            let base64_data = base64::encode(&bytes);
            let filename = format!(
                "挖空练习_{}.{}",
                request.topic,
                if request.format == "pdf" {
                    "pdf"
                } else {
                    "docx"
                }
            );

            let response = document::DocumentResponse {
                data: base64_data,
                format: request.format,
                filename,
            };

            println!(
                "[Success] 文档生成成功，Base64 长度: {} 字符",
                response.data.len()
            );
            ApiResponse::success(response)
        }
        Err(e) => {
            eprintln!("[Error] 生成文档失败: {:?}", e);
            ApiResponse::error(format!("生成文档失败: {}", e))
        }
    }
}

#[tauri::command]
fn parse_docx_cmd(data: Vec<u8>) -> ApiResponse<document::ParseResult> {
    println!("[Command] parse_docx_cmd: data_len={}", data.len());
    match document::parse_docx(&data) {
        Ok(result) => ApiResponse::success(result),
        Err(e) => {
            eprintln!("[Error] 解析 DOCX 失败: {:?}", e);
            ApiResponse::error(format!("解析 DOCX 失败: {}", e))
        }
    }
}

// 内存中的会话状态（简单实现，重启丢失）
static ACTIVE_SESSION: Lazy<Mutex<Option<PomodoroSession>>> = Lazy::new(|| Mutex::new(None));

/// 番茄钟会话状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroSession {
    pub session_id: String,
    pub plan_id: Option<i64>,
    pub config: SessionConfig,
    pub state: SessionState,
    pub current_pomo: i32, // 当前第几个番茄
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub paused_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub focus_duration: i32, // 秒
    pub short_break: i32,
    pub long_break: i32,
    pub pomos_until_long_break: i32,
    pub daily_target: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SessionState {
    Idle,
    Focusing {
        ends_at: chrono::DateTime<chrono::Utc>,
    },
    ShortBreak {
        ends_at: chrono::DateTime<chrono::Utc>,
    },
    LongBreak {
        ends_at: chrono::DateTime<chrono::Utc>,
    },
    Paused {
        remaining_seconds: i32,
        previous_state: String,
    },
}

// ==================== 主函数 ====================

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app.path_resolver().app_data_dir()
                .unwrap_or_else(|| PathBuf::from("."));
            std::fs::create_dir_all(&app_dir).ok();

            // 初始化数据库
            match db::init_db(app_dir) {
                Ok(_) => println!("[Setup] 数据库初始化成功"),
                Err(e) => eprintln!("[Error] 数据库初始化失败: {:?}", e),
            }

            // 初始化番茄钟
            services::pomodoro_service::init_runtime_state();
            println!("[Setup] 番茄钟运行时状态初始化完成");

            // 启动RAG服务（异步）
            let app_handle = app.handle();
            tauri::async_runtime::spawn(async move {
                match init_rag_service().await {
                    Ok(_) => println!("[Setup] RAG服务启动成功"),
                    Err(e) => {
                        eprintln!("[Setup] RAG服务启动失败: {}", e);
                        app_handle.emit_all("rag-status", "failed").ok();
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|event| {
            if let tauri::WindowEvent::Destroyed = event.event() {
                // 停止RAG服务
                if let Some(manager) = rag::RAG_MANAGER.get() {
                    manager.stop_service();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // 计划模板命令
            get_templates_cmd,
            get_template_cmd,
            create_template_cmd,
            update_template_cmd,
            delete_template_cmd,
            // 学习记录命令
            get_studies_cmd,
            create_study_cmd,
            delete_study_cmd,
            // 知识树节点命令
            get_tree_nodes_cmd,
            get_tree_node_cmd,
            create_tree_node_cmd,
            update_tree_node_cmd,
            update_tree_node_business_data_cmd,
            delete_tree_node_cmd,
            move_tree_node_cmd,
            // 文档处理命令
            generate_document_cmd,
            parse_docx_cmd,
            // 计划查询
            get_plan_by_ref_id_cmd,
            // 番茄钟配置管理命令
            get_pomodoros_by_plan_cmd,
            create_pomodoro_cmd,
            update_pomodoro_cmd,
            delete_pomodoro_cmd,
            // 番茄钟计时器控制命令
            start_pomodoro_timer_cmd,
            pause_pomodoro_timer_cmd,
            resume_pomodoro_timer_cmd,
            stop_pomodoro_timer_cmd,
            get_pomodoro_timer_state_cmd,
            // 番茄钟休息模式命令（新增）
            start_pomodoro_break_cmd,
            complete_pomodoro_break_cmd,
            skip_pomodoro_break_cmd,
            // 番茄钟完成和统计命令
            complete_pomodoro_timer_cmd,
            interrupt_pomodoro_timer_cmd,
            get_pomodoro_stats_cmd,
            get_today_pomodoro_records_cmd,
            get_pomodoro_plan_stats_cmd,
            get_pomodoro_today_overview_cmd,
            get_pomodoro_daily_stats_cmd,
            create_memory_unit_cmd,
            batch_create_memory_units_cmd,
            get_due_memory_units_cmd,
            submit_memory_review_cmd,
            create_review_session_cmd,
            get_memory_dashboard_cmd,
            link_note_to_plan_cmd,
            get_linked_notes_cmd,

            create_highlight_cmd,
            get_highlights_cmd,
            delete_highlight_cmd,
            batch_delete_highlights_cmd,
           // 高亮与卡片关联查询
            get_highlight_unit_mappings_cmd,
            get_memory_units_by_node_cmd,
            get_masks_by_node_cmd,
            save_masks_cmd,
            delete_mask_cmd,
            // 新增RAG命令
            rag::index_note_cmd,
            rag::rag_search_cmd,
            rag::delete_node_index_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
