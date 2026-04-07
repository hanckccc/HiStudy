// src/commands/rag.rs
use crate::services::python_rag_service::{PythonRagManager, IndexNoteRequest, SearchRequest, SearchResponse};
use crate::models::ApiResponse;
use std::sync::Arc;
use once_cell::sync::OnceCell;

pub(crate) static RAG_MANAGER: OnceCell<Arc<PythonRagManager>> = OnceCell::new();

/// 初始化RAG服务（应用启动时调用）
pub async fn init_rag_service() -> Result<(), String> {
    let manager = PythonRagManager::new()?;
    manager.start_service().await?;
    RAG_MANAGER.set(Arc::new(manager))
        .map_err(|_| "RAG服务已初始化".to_string())?;
    Ok(())
}

#[tauri::command]  // ← 改这里：#[command] -> #[tauri::command]
pub async fn index_note_cmd(
    node_id: i64,
    title: String,
    content: String,
) -> Result<ApiResponse<Vec<String>>, String> {  // ← 改这里：ApiResponse -> Result<ApiResponse, String>
    let manager = match RAG_MANAGER.get() {
        Some(m) => m,
        None => return Ok(ApiResponse::error("RAG服务未初始化".to_string())),  // ← 加 Ok()
    };

    let request = IndexNoteRequest {
        node_id,
        title,
        content,
        metadata: None,
    };

    match manager.index_note(request).await {
        Ok(ids) => Ok(ApiResponse::success(ids)),  // ← 加 Ok()
        Err(e) => Ok(ApiResponse::error(e)),       // ← 加 Ok()
    }
}

#[tauri::command]  // ← 改这里
pub async fn rag_search_cmd(
    query: String,
    top_k: Option<i32>,
    filter_node_ids: Option<Vec<i64>>,
) -> Result<ApiResponse<SearchResponse>, String> {  // ← 改这里
    let manager = match RAG_MANAGER.get() {
        Some(m) => m,
        None => return Ok(ApiResponse::error("RAG服务未初始化".to_string())),  // ← 加 Ok()
    };

    let request = SearchRequest {
        query,
        top_k: top_k.unwrap_or(5),
        filter_node_ids,
    };

    match manager.search(request).await {
        Ok(resp) => Ok(ApiResponse::success(resp)),  // ← 加 Ok()
        Err(e) => Ok(ApiResponse::error(e)),        // ← 加 Ok()
    }
}

#[tauri::command]  // ← 改这里
pub async fn delete_node_index_cmd(node_id: i64) -> Result<ApiResponse<bool>, String> {  // ← 改这里
    // 实现删除逻辑...
    Ok(ApiResponse::success(true))  // ← 加 Ok()
}