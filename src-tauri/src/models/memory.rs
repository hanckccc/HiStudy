// src/models/memory.rs（更新版 - 添加 camelCase 序列化）

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 高亮/划重点（数据库实体）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]  // 添加这行，自动转换 snake_case -> camelCase
pub struct Highlight {
    pub id: i64,
    pub node_id: i64,
    pub text: String,
    pub color: HighlightColor,
    pub context_before: Option<String>,
    pub context_after: Option<String>,
    pub start_pos: Option<i32>,
    pub end_pos: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HighlightColor {
    Yellow,
    Green,
    Red,
    Blue,
}

impl HighlightColor {
    pub fn as_str(&self) -> &'static str {
        match self {
            HighlightColor::Yellow => "yellow",
            HighlightColor::Green => "green",
            HighlightColor::Red => "red",
            HighlightColor::Blue => "blue",
        }
    }

    /// 转换为SRS初始参数：(初始间隔天数, 初始简易度)
    pub fn to_srs_params(&self) -> (i32, f32) {
        match self {
            HighlightColor::Red => (1, 2.0),      // 难点：短间隔，低简易度
            HighlightColor::Yellow => (1, 2.3),   // 重点：标准
            HighlightColor::Green => (3, 2.5),    // 掌握：长间隔，高简易度
            HighlightColor::Blue => (1, 2.2),     // 疑问：短间隔
        }
    }
}

impl From<String> for HighlightColor {
    fn from(s: String) -> Self {
        match s.as_str() {
            "green" => HighlightColor::Green,
            "red" => HighlightColor::Red,
            "blue" => HighlightColor::Blue,
            _ => HighlightColor::Yellow,
        }
    }
}

impl From<&str> for HighlightColor {
    fn from(s: &str) -> Self {
        match s {
            "green" => HighlightColor::Green,
            "red" => HighlightColor::Red,
            "blue" => HighlightColor::Blue,
            _ => HighlightColor::Yellow,
        }
    }
}

/// SRS数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SrsData {
    pub interval_days: i32,
    pub repetition_count: i32,
    pub ease_factor: f32,
    pub next_review: DateTime<Utc>,
    pub last_review: Option<DateTime<Utc>>,
}

/// 记忆单元状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    New,
    Learning,
    Review,
    Mastered,
    Lapsed,
}

impl MemoryStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            MemoryStatus::New => "new",
            MemoryStatus::Learning => "learning",
            MemoryStatus::Review => "review",
            MemoryStatus::Mastered => "mastered",
            MemoryStatus::Lapsed => "lapsed",
        }
    }
}

impl From<String> for MemoryStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "learning" => MemoryStatus::Learning,
            "review" => MemoryStatus::Review,
            "mastered" => MemoryStatus::Mastered,
            "lapsed" => MemoryStatus::Lapsed,
            _ => MemoryStatus::New,
        }
    }
}

/// 记忆统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemoryStats {
    pub total_reviews: i32,
    pub correct_streak: i32,
    pub max_streak: i32,
    pub avg_response_ms: Option<i32>,
}

/// 记忆单元/挖空卡片（核心实体）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryUnit {
    pub id: i64,
    pub highlight_id: i64,
    pub node_id: i64,
    pub plan_id: Option<i64>,

    pub question: String,
    pub answer: String,
    pub full_context: Option<String>,

    pub source_color: HighlightColor,
    pub ai_generated: bool,
    pub ai_variant_of: Option<i64>,

    pub srs: SrsData,
    pub status: MemoryStatus,
    pub stats: MemoryStats,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 复习记录
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewLog {
    pub id: i64,
    pub unit_id: i64,
    pub session_id: String,

    pub presented_at: DateTime<Utc>,
    pub revealed_at: Option<DateTime<Utc>>,
    pub rated_at: DateTime<Utc>,

    pub response_time_ms: Option<i32>,
    pub quality_score: i32,

    pub previous_interval: i32,
    pub new_interval: i32,
    pub previous_ease: f32,
    pub new_ease: f32,
    pub previous_status: String,
    pub new_status: String,

    pub pomodoro_session_id: Option<i64>,
}

/// 会话统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
    pub total_units: i32,
    pub completed_units: i32,
    pub correct_count: i32,
    pub hard_count: i32,
    pub total_time_ms: Option<i32>,
}

/// 复习会话
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSession {
    pub id: String,
    pub plan_id: Option<i64>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,

    pub stats: SessionStats,

    pub linked_pomodoro_config_id: Option<i64>,
}

/// 会话进度
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionProgress {
    pub completed: i32,
    pub total: i32,
    pub correct_rate: f32,
    pub estimated_remaining_ms: i32,
}

/// 关联笔记摘要
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedNoteSummary {
    pub node_id: i64,
    pub node_name: String,
    pub total_units: i32,
    pub due_units: i32,
    pub mastered_rate: f32,
}

/// Dashboard统计
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryDashboardStats {
    pub total_units: i32,
    pub mastered_units: i32,
    pub learning_units: i32,
    pub new_units: i32,
    pub lapsed_units: i32,

    pub due_today: i32,
    pub due_tomorrow: i32,
    pub due_this_week: i32,

    pub mastery_rate: f32,

    pub reviews_today: i32,
    pub reviews_this_week: i32,
    pub correct_rate_7d: f32,
}

// ==================== API 请求/响应类型 ====================

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHighlightRequest {
    pub node_id: i64,
    pub text: String,
    pub color: HighlightColor,
    pub context_before: Option<String>,
    pub context_after: Option<String>,
    pub start_pos: Option<i32>,
    pub end_pos: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCreateMemoryUnitsRequest {
    pub node_id: i64,
    pub highlight_ids: Vec<i64>,
    pub plan_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitReviewRequest {
    pub unit_id: i64,
    pub quality_score: i32,
    pub response_time_ms: Option<i32>,
    pub revealed: bool,
    pub session_id: String,
    pub pomodoro_session_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitReviewResponse {
    pub unit: MemoryUnit,
    pub next_due: Option<DateTime<Utc>>,
    pub session_progress: SessionProgress,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchDeleteHighlightsRequest {
    pub highlight_ids: Vec<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkNoteRequest {
    pub plan_id: i64,
    pub node_id: i64,
}

/// 待复习响应
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueReviewResponse {
    pub total_due: i32,
    pub new_count: i32,
    pub review_count: i32,
    pub lapsed_count: i32,
    pub estimated_minutes: i32,
    pub units: Vec<MemoryUnit>,
}

// src/models/memory.rs
// 添加到现有文件中

/// 高亮与记忆单元的映射关系
#[derive(Debug, Serialize)]
pub struct HighlightUnitMapping {
    pub highlight_id: i64,
    pub unit_id: i64,
}

/// 记忆单元查询结果（简化版，用于列表展示）
#[derive(Debug, Serialize)]
pub struct MemoryUnitSummary {
    pub id: i64,
    pub highlight_id: i64,
    pub node_id: i64,
    pub question: String,
    pub answer: String,
    pub full_context: Option<String>,
    pub source_color: String,  // yellow/green/red/blue
    pub status: String,        // new/learning/review/mastered/lapsed
    pub srs: SrsData,
    pub stats: MemoryStats,
    pub created_at: String,
    pub updated_at: String,
}
