// src/commands/memory.rs


use crate::models::memory::*;
use crate::services::memory_service::MemoryService;
use crate::models::ApiResponse;
use tauri::{command, State};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 请求类型 ====================

#[derive(Debug, Clone, Deserialize)]
pub struct CreateHighlightRequest {
    pub node_id: i64,
    pub text: String,
    pub color: String,
    pub context_before: Option<String>,
    pub context_after: Option<String>,
    pub start_pos: Option<i32>,
    pub end_pos: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BatchDeleteHighlightsRequest {
    pub highlight_ids: Vec<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMemoryUnitRequest {
    pub highlight_id: i64,
    pub node_id: i64,
    pub plan_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BatchCreateMemoryUnitsRequest {
    pub node_id: i64,
    pub highlight_ids: Vec<i64>,
    pub plan_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SubmitReviewRequest {
    pub unit_id: i64,
    pub quality_score: i32,
    pub response_time_ms: Option<i32>,
    pub revealed: bool,
    pub session_id: String,
    pub pomodoro_session_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubmitReviewResponse {
    pub unit: MemoryUnit,
    pub next_due: Option<chrono::DateTime<chrono::Utc>>,
    pub session_progress: SessionProgress,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionProgress {
    pub completed: i32,
    pub total: i32,
    pub correct_rate: f32,
    pub estimated_remaining_ms: i32,
}

// ==================== 高亮命令 ====================

#[command]
pub fn create_highlight_cmd(request: CreateHighlightRequest) -> ApiResponse<Highlight> {
    let color = match request.color.as_str() {
        "green" => HighlightColor::Green,
        "red" => HighlightColor::Red,
        "blue" => HighlightColor::Blue,
        _ => HighlightColor::Yellow,
    };

    match MemoryService::create_highlight(
        request.node_id,
        request.text,
        color,
        request.context_before,
        request.context_after,
        request.start_pos,
        request.end_pos,
    ) {
        Ok(highlight) => ApiResponse::success(highlight),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_highlights_cmd(node_id: i64) -> ApiResponse<Vec<Highlight>> {
    match MemoryService::get_highlights_by_node(node_id) {
        Ok(highlights) => ApiResponse::success(highlights),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn delete_highlight_cmd(highlight_id: i64) -> ApiResponse<()> {
    match MemoryService::delete_highlight(highlight_id) {
        Ok(()) => ApiResponse::success(()),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn batch_delete_highlights_cmd(request: BatchDeleteHighlightsRequest) -> ApiResponse<()> {
    match MemoryService::batch_delete_highlights(request.highlight_ids) {
        Ok(()) => ApiResponse::success(()),
        Err(e) => ApiResponse::error(e),
    }
}

// ==================== 记忆单元命令 ====================

#[command]
pub fn create_memory_unit_cmd(request: CreateMemoryUnitRequest) -> ApiResponse<i64> {
    match MemoryService::create_from_highlight(request.highlight_id, request.node_id, request.plan_id) {
        Ok(id) => ApiResponse::success(id),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn batch_create_memory_units_cmd(request: BatchCreateMemoryUnitsRequest) -> ApiResponse<Vec<i64>> {
    match MemoryService::batch_create_from_highlights(request.node_id, request.highlight_ids, request.plan_id) {
        Ok(ids) => ApiResponse::success(ids),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_due_memory_units_cmd(
    plan_id: Option<i64>,
    node_id: Option<i64>,
    limit: i32,
) -> ApiResponse<Vec<MemoryUnit>> {
    match MemoryService::get_due_units(plan_id, node_id, limit) {
        Ok(units) => ApiResponse::success(units),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn submit_memory_review_cmd(request: SubmitReviewRequest) -> ApiResponse<SubmitReviewResponse> {
    match MemoryService::submit_review(crate::memory::SubmitReviewRequest {
        unit_id: request.unit_id,
        quality_score: request.quality_score,
        response_time_ms: request.response_time_ms,
        revealed: request.revealed,
        session_id: request.session_id,
        pomodoro_session_id: request.pomodoro_session_id,
    }) {
        Ok(response) => ApiResponse::success(SubmitReviewResponse {
            unit: response.unit,
            next_due: response.next_due,
            session_progress: SessionProgress {
                completed: response.session_progress.completed,
                total: response.session_progress.total,
                correct_rate: response.session_progress.correct_rate,
                estimated_remaining_ms: response.session_progress.estimated_remaining_ms,
            },
        }),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn create_review_session_cmd(
    plan_id: Option<i64>,
    linked_pomodoro_config_id: Option<i64>,
) -> ApiResponse<ReviewSession> {
    match MemoryService::create_session(plan_id, linked_pomodoro_config_id) {
        Ok(session) => ApiResponse::success(session),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_memory_dashboard_cmd(plan_id: Option<i64>) -> ApiResponse<MemoryDashboardStats> {
    match MemoryService::get_dashboard_stats(plan_id) {
        Ok(stats) => ApiResponse::success(stats),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn link_note_to_plan_cmd(plan_id: i64, node_id: i64) -> ApiResponse<()> {
    match MemoryService::link_note_to_plan(plan_id, node_id) {
        Ok(()) => ApiResponse::success(()),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_linked_notes_cmd(plan_id: i64) -> ApiResponse<Vec<LinkedNoteSummary>> {
    match MemoryService::get_linked_notes(plan_id) {
        Ok(notes) => ApiResponse::success(notes),
        Err(e) => ApiResponse::error(e),
    }
}
/// 获取笔记下高亮与记忆单元的映射关系
#[command]
pub fn get_highlight_unit_mappings_cmd(node_id: i64) -> ApiResponse<Vec<HighlightUnitMapping>> {
    match MemoryService::get_highlight_unit_mappings(node_id) {
        Ok(mappings) => ApiResponse::success(mappings),
        Err(e) => ApiResponse::error(e),
    }
}

/// 获取笔记下所有记忆单元详情
#[command]
pub fn get_memory_units_by_node_cmd(node_id: i64) -> ApiResponse<Vec<MemoryUnitSummary>> {
    match MemoryService::get_memory_units_by_node(node_id) {
        Ok(units) => ApiResponse::success(units),
        Err(e) => ApiResponse::error(e),
    }
}