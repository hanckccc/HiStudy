// src/services/memory_service.rs（新建文件）

use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;
use crate::db::memory::MemoryDb;
use crate::db::get_db;
use crate::models::memory::*;
use crate::services::srs_engine::SRSEngine;

pub struct MemoryService;



impl MemoryService {
    /// 创建高亮
    pub fn create_highlight(
        node_id: i64,
        text: String,
        color: HighlightColor,
        context_before: Option<String>,
        context_after: Option<String>,
        start_pos: Option<i32>,
        end_pos: Option<i32>,
    ) -> Result<Highlight, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::create_highlight(
            &conn,
            node_id,
            &text,
            color.as_str(),
            context_before.as_deref(),
            context_after.as_deref(),
            start_pos,
            end_pos,
        )
            .map_err(|e| format!("创建高亮失败: {}", e))
    }

    /// 获取笔记的所有高亮
    pub fn get_highlights_by_node(node_id: i64) -> Result<Vec<Highlight>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_highlights_by_node(&conn, node_id)
            .map_err(|e| format!("获取高亮失败: {}", e))
    }

    /// 删除高亮
    pub fn delete_highlight(highlight_id: i64) -> Result<(), String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::delete_highlight(&conn, highlight_id)
            .map_err(|e| format!("删除高亮失败: {}", e))
    }

    /// 批量删除高亮
    pub fn batch_delete_highlights(highlight_ids: Vec<i64>) -> Result<(), String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::batch_delete_highlights(&conn, &highlight_ids)
            .map_err(|e| format!("批量删除高亮失败: {}", e))
    }

    // ==================== 单元管理 ====================

    pub fn create_from_highlight(highlight_id: i64, node_id: i64, plan_id: Option<i64>) -> Result<i64, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::create_from_highlight(&conn, highlight_id, node_id, plan_id)
            .map_err(|e| format!("创建记忆单元失败: {}", e))
    }

    pub fn batch_create_from_highlights(
        node_id: i64,
        highlight_ids: Vec<i64>,
        plan_id: Option<i64>,
    ) -> Result<Vec<i64>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::batch_create_from_highlights(&conn, node_id, &highlight_ids, plan_id)
            .map_err(|e| format!("批量创建失败: {}", e))
    }

    // ==================== 复习调度 ====================

    pub fn get_due_units(plan_id: Option<i64>, node_id: Option<i64>, limit: i32) -> Result<Vec<MemoryUnit>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_due_units(&conn, plan_id, node_id, limit)
            .map_err(|e| format!("查询待复习失败: {}", e))
    }

    pub fn submit_review(request: SubmitReviewRequest) -> Result<SubmitReviewResponse, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let mut conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        // 记录复习日志
        let now = Utc::now();
        let unit = MemoryDb::get_unit_by_id(&conn, request.unit_id)
            .map_err(|e| format!("获取单元失败: {}", e))?;

        conn.execute(
            "INSERT INTO review_logs
             (unit_id, session_id, presented_at, revealed_at, rated_at,
              response_time_ms, quality_score, previous_interval, new_interval,
              previous_ease, new_ease, previous_status, new_status, pomodoro_session_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                request.unit_id,
                request.session_id,
                now.to_rfc3339(),
                if request.revealed { Some(now.to_rfc3339()) } else { None },
                now.to_rfc3339(),
                request.response_time_ms,
                request.quality_score,
                unit.srs.interval_days,
                0, // new_interval 将在update_srs中计算
                unit.srs.ease_factor,
                0.0,
                unit.status.as_str().to_string(),
                "",
                request.pomodoro_session_id,
            ],
        ).map_err(|e| format!("记录复习日志失败: {}", e))?;

        // 更新SRS
        let updated_unit = MemoryDb::update_srs(
            &mut conn,
            request.unit_id,
            request.quality_score,
            request.response_time_ms,
        ).map_err(|e| format!("更新SRS失败: {}", e))?;

        // 获取下一张
        let next_due = MemoryDb::get_due_units(&conn, unit.plan_id, None, 1)
            .ok()
            .and_then(|units| units.into_iter().next())
            .map(|u| u.srs.next_review);

        // 计算会话进度
        let progress = Self::get_session_progress(&conn, &request.session_id)?;

        Ok(SubmitReviewResponse {
            unit: updated_unit,
            next_due,
            session_progress: progress,
        })
    }

    fn get_session_progress(conn: &rusqlite::Connection, session_id: &str) -> Result<SessionProgress, String> {
        let (completed,): (i32,) = conn.query_row(
            "SELECT COUNT(*) FROM review_logs WHERE session_id = ?1",
            params![session_id],
            |row| Ok((row.get(0)?,)),
        ).map_err(|e| format!("查询进度失败: {}", e))?;

        // 预估总数量（实际应该从session表获取）
        let total = completed + 5;

        Ok(SessionProgress {
            completed,
            total,
            correct_rate: 0.0, // 简化
            estimated_remaining_ms: (total - completed) * 120000,
        })
    }

    // ==================== 会话管理 ====================

    pub fn create_session(plan_id: Option<i64>, linked_pomodoro_config_id: Option<i64>) -> Result<ReviewSession, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        let session_id = Uuid::new_v4().to_string();
        let now = Utc::now();

        // 获取待复习数量作为预估总数
        let total_units = MemoryDb::get_due_units(&conn, plan_id, None, 1000)
            .map(|units| units.len() as i32)
            .unwrap_or(0);

        conn.execute(
            "INSERT INTO review_sessions
             (id, plan_id, started_at, total_units, linked_pomodoro_config_id)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                session_id,
                plan_id,
                now.to_rfc3339(),
                total_units,
                linked_pomodoro_config_id,
            ],
        ).map_err(|e| format!("创建会话失败: {}", e))?;

        Ok(ReviewSession {
            id: session_id,
            plan_id,
            started_at: now,
            ended_at: None,
            stats: SessionStats {
                total_units,
                completed_units: 0,
                correct_count: 0,
                hard_count: 0,
                total_time_ms: None,
            },
            linked_pomodoro_config_id,
        })
    }

    // ==================== 统计 ====================

    pub fn get_dashboard_stats(plan_id: Option<i64>) -> Result<MemoryDashboardStats, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_dashboard_stats(&conn, plan_id)
            .map_err(|e| format!("获取统计失败: {}", e))
    }

    // ==================== 计划-笔记关联 ====================

    pub fn link_note_to_plan(plan_id: i64, node_id: i64) -> Result<(), String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::link_note_to_plan(&conn, plan_id, node_id)
            .map_err(|e| format!("关联失败: {}", e))
    }

    pub fn get_linked_notes(plan_id: i64) -> Result<Vec<LinkedNoteSummary>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_linked_notes(&conn, plan_id)
            .map_err(|e| format!("查询失败: {}", e))
    }

    /// 获取笔记下高亮与记忆单元的映射关系
    pub fn get_highlight_unit_mappings(node_id: i64) -> Result<Vec<HighlightUnitMapping>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_highlight_unit_mappings(&conn, node_id)
            .map_err(|e| format!("查询高亮单元映射失败: {}", e))
    }

    /// 获取笔记下所有记忆单元
    pub fn get_memory_units_by_node(node_id: i64) -> Result<Vec<MemoryUnitSummary>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        MemoryDb::get_memory_units_by_node(&conn, node_id)
            .map_err(|e| format!("查询记忆单元失败: {}", e))
    }
}