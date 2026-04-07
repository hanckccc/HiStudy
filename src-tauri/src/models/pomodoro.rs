// src/models/pomodoro.rs
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 番茄钟类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroType {
    Study,      // 学习 - 白噪音
    Sport,      // 运动 - 激情音乐
    Meditation, // 冥想 - 白噪音
    Other,      // 其他 - 静音
}

impl PomodoroType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PomodoroType::Study => "study",
            PomodoroType::Sport => "sport",
            PomodoroType::Meditation => "meditation",
            PomodoroType::Other => "other",
        }
    }

    pub fn default_music(&self) -> Option<&'static str> {
        match self {
            PomodoroType::Study => Some("white_noise_study.mp3"),
            PomodoroType::Sport => Some("energetic_sport.mp3"),
            PomodoroType::Meditation => Some("white_noise_meditation.mp3"),
            PomodoroType::Other => None,
        }
    }
}

/// 番茄钟状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroStatus {
    Idle,       // 空闲
    Running,    // 运行中
    Paused,     // 已暂停
    Completed,  // 已完成
    Interrupted,// 已中断
}

/// 番茄钟阶段（新增）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroPhase {
    Focus,      // 专注阶段
    ShortBreak, // 短休息
    LongBreak,  // 长休息
    Idle,       // 空闲
}

/// 番茄钟配置（数据库实体）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroConfig {
    pub id: i64,
    pub plan_id: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub pomodoro_type: PomodoroType,
    pub duration: i32,           // 专注时长（分钟）
    pub break_duration: i32,     // 休息时长（分钟）
    pub use_default_music: bool,
    pub music_url: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 创建配置请求
#[derive(Debug, Clone, Deserialize)]
pub struct CreatePomodoroConfig {
    pub plan_id: i64,
    pub name: String,
    #[serde(rename = "type")]
    pub pomodoro_type: PomodoroType,
    pub duration: i32,
    pub break_duration: i32,
    pub use_default_music: bool,
    pub music_url: Option<String>,
}

/// 更新配置请求
#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePomodoroConfig {
    pub name: Option<String>,
    pub duration: Option<i32>,
    pub break_duration: Option<i32>,
    pub use_default_music: Option<bool>,
    pub music_url: Option<String>,
    pub sort_order: Option<i32>,
}

/// 番茄钟运行时状态（内存中，不持久化）- 已更新
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroTimerState {
    pub config_id: i64,
    pub status: PomodoroStatus,
    pub phase: PomodoroPhase,              // 当前阶段（新增）
    pub remaining_seconds: i32,
    pub total_seconds: i32,
    pub started_at: Option<DateTime<Utc>>,
    pub paused_at: Option<DateTime<Utc>>,

    // 统计信息（新增）
    pub completed_focus_count: i32,        // 已完成专注次数
    pub total_focus_count: i32,            // 总专注次数目标

    // 休息配置（新增）
    pub short_break_duration: i32,         // 短休息时长（秒）
    pub long_break_duration: i32,          // 长休息时长（秒）
    pub focus_count_before_long_break: i32, // 几个专注后长休息

    // 当前阶段配置（新增）
    pub current_phase_duration: i32,       // 当前阶段总时长（秒）
}

/// 番茄钟记录（执行历史）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroRecord {
    pub id: i64,
    pub config_id: i64,
    pub plan_id: Option<i64>,
    pub duration: i32,           // 实际专注秒数
    pub target_duration: i32,    // 目标专注秒数
    pub status: RecordStatus,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub note: Option<String>,
    pub phase: Option<String>,   // 阶段（新增）
}

/// 记录状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordStatus {
    Completed,
    Interrupted,
    Cancelled,
}

/// 每日统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PomodoroDailyStats {
    pub date: String,            // YYYY-MM-DD
    pub plan_id: Option<i64>,
    pub total_count: i32,
    pub total_minutes: i32,
    pub interrupted_count: i32,
}

/// 计划统计（用于前端展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanPomodoroStats {
    pub plan_id: i64,
    pub plan_name: String,           // 计划名称（新增）
    pub today_completed: i32,        // 今日完成数
    pub today_minutes: i32,          // 今日专注分钟数
    pub total_completed: i32,        // 总计完成数
    pub total_minutes: i32,          // 总计专注分钟数
    pub active_configs: i32,         // 当前激活的配置数
    pub week_completed: i32,         // 本周完成数（新增）
    pub streak_days: i32,            // 连续打卡天数（新增）
}

/// API 统一响应格式
#[derive(Debug, Clone, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(msg: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg),
        }
    }
}

/// 完成番茄钟请求
#[derive(Debug, Clone, Deserialize)]
pub struct CompletePomodoroRequest {
    pub config_id: i64,
    pub actual_duration: i32,  // 实际专注秒数（前端传来，用于校验）
    pub note: Option<String>,
    pub phase: Option<String>,   // 阶段（新增）
}

/// 每日统计（数据库返回）
#[derive(Debug, Clone, Serialize)]
pub struct DailyStat {
    pub date: String,
    pub total_count: i32,
    pub total_minutes: i32,
    pub interrupted_count: i32,
}

/// 今日概览
#[derive(Debug, Clone, Serialize)]
pub struct TodayOverview {
    pub total_pomodoros: i32,
    pub total_minutes: i32,
    pub completed_plans: i32,
}

/// 休息类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakType {
    Short,
    Long,
}

/// 开始休息请求
#[derive(Debug, Clone, Deserialize)]
pub struct StartBreakRequest {
    pub config_id: i64,
    pub break_duration: i32,  // 休息时长（秒）
    pub is_long_break: bool,  // 是否长休息
}

/// 休息记录（可选，如果需要单独记录休息）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakRecord {
    pub id: i64,
    pub config_id: i64,
    pub duration: i32,           // 休息秒数
    pub break_type: BreakType,   // 短休息/长休息
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

/// 阶段切换响应（新增）
#[derive(Debug, Clone, Serialize)]
pub struct PhaseTransitionResponse {
    pub previous_phase: PomodoroPhase,
    pub current_phase: PomodoroPhase,
    pub timer_state: PomodoroTimerState,
    pub rest_duration: i32,      // 如果是休息阶段，返回休息时长
}