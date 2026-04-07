// src/models/mask.rs（新建文件）

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 文本遮罩（画布式挖空）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mask {
    pub id: String,              // 唯一标识符（前端生成）
    pub node_id: i64,
    pub x: f64,                  // 相对于容器的 X 坐标（像素）
    pub y: f64,                  // 相对于容器的 Y 坐标（像素）
    pub width: f64,              // 遮罩宽度（像素）
    pub height: f64,             // 遮罩高度（像素）
    pub color: MaskColor,        // 遮罩颜色分类
    pub text: Option<String>,    // 遮罩下的文本内容（可选）
    pub revealed: bool,        // 是否显示内容（默认 false）
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MaskColor {
    Yellow,  // 重点
    Green,   // 掌握
    Red,     // 难点
    Blue,    // 疑问
}

impl MaskColor {
    pub fn as_str(&self) -> &'static str {
        match self {
            MaskColor::Yellow => "yellow",
            MaskColor::Green => "green",
            MaskColor::Red => "red",
            MaskColor::Blue => "blue",
        }
    }
}

impl From<String> for MaskColor {
    fn from(s: String) -> Self {
        match s.as_str() {
            "green" => MaskColor::Green,
            "red" => MaskColor::Red,
            "blue" => MaskColor::Blue,
            _ => MaskColor::Yellow,
        }
    }
}

/// API 请求/响应类型
#[derive(Debug, Clone, Deserialize)]
pub struct SaveMasksRequest {
    pub node_id: i64,
    pub masks: Vec<MaskData>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MaskData {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub color: String,
    pub text: Option<String>,
    pub revealed: bool,
    pub created_at: Option<String>,
}