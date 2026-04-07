// src/models/plan_extensions.rs
use serde::{Deserialize, Serialize};
use chrono::NaiveDate;

/// 番茄钟预设配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PomodoroPreset {
    #[serde(default = "default_focus")]
    pub focus_duration: i32,
    #[serde(default = "default_short_break")]
    pub short_break: i32,
    #[serde(default = "default_long_break")]
    pub long_break: i32,
    #[serde(default = "default_pomos_until_long")]
    pub pomos_until_long_break: i32,
    #[serde(default = "default_daily_target")]
    pub daily_target: i32,
}

fn default_focus() -> i32 { 25 }
fn default_short_break() -> i32 { 5 }
fn default_long_break() -> i32 { 15 }
fn default_pomos_until_long() -> i32 { 4 }
fn default_daily_target() -> i32 { 8 }

/// 检查清单项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChecklistItem {
    pub task: String,
    #[serde(default)]
    pub estimated_pomos: i32,
    #[serde(default)]
    pub completed: bool,
}

/// 学习计划扩展数据（存入 business_data JSON）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanBusinessData {
    #[serde(default)]
    pub pomodoro_preset: PomodoroPreset,
    #[serde(default)]
    pub checklist: Vec<ChecklistItem>,
    #[serde(default)]
    pub linked_nodes: Vec<i64>,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default = "default_difficulty")]
    pub difficulty: String,
}

fn default_category() -> String { "daily".to_string() }
fn default_difficulty() -> String { "medium".to_string() }

impl PlanBusinessData {
    pub fn with_defaults() -> Self {
        Self::default()
    }
}

/// 创建计划的请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePlanRequest {
    pub name: String,
    pub category: String,
    pub difficulty: String,
    pub preset: PomodoroPreset,
    pub checklist: Vec<ChecklistItem>,
    pub parent_id: Option<i64>,
}