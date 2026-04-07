pub mod pomodoro;
pub mod plan_extensions;
pub mod memory;
pub mod mask;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 基础类型 ====================

/// 节点类型枚举（替代字符串）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Folder,
    Note,
    Template,
    // 未来扩展：MindMap, Flashcard 等
}

impl NodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeType::Folder => "folder",
            NodeType::Note => "note",
            NodeType::Template => "template",
        }
    }
}

/// 节点类型配置（用于校验逻辑）
#[derive(Debug, Clone)]
pub struct NodeTypeConfig {
    pub requires_parent: bool,
    pub allows_content: bool,
    pub allows_highlights: bool,
    pub requires_business_data: bool,
    pub description: &'static str,
}

impl NodeType {
    pub fn config(&self) -> NodeTypeConfig {
        match self {
            NodeType::Folder => NodeTypeConfig {
                requires_parent: false,
                allows_content: false,
                allows_highlights: false,
                requires_business_data: false,
                description: "文件夹",
            },
            NodeType::Note => NodeTypeConfig {
                requires_parent: true,
                allows_content: true,
                allows_highlights: true,
                requires_business_data: false,
                description: "普通笔记",
            },
            NodeType::Template => NodeTypeConfig {
                requires_parent: true,
                allows_content: true,
                allows_highlights: false,
                requires_business_data: true,
                description: "学习计划",
            },
        }
    }
}

// ==================== 业务数据类型 ====================

/// 业务数据分类（用于前端区分）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum BusinessData {
    #[serde(rename = "plan_template")]
    PlanTemplate(PlanTemplateData),
    // 未来扩展其他业务类型
}

/// 计划模板专用数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanTemplateData {
    pub plan_name: String,
    pub task_type: String,
    pub plan_frequency: String,
    pub target_value: i64,
    pub reward_points: i64,
    pub penalty_points: i64,
    pub description: Option<String>,
    pub disabled: bool,
}

/// 高亮数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightData {
    pub id: Option<i64>,
    pub text: String,
    pub color: String,
    pub timestamp: Option<String>,
    pub context_before: Option<String>,
    pub context_after: Option<String>,
    pub start_pos: Option<usize>,
    pub end_pos: Option<usize>,
}

// ==================== 数据库模型 ====================

/// 计划模板（数据库表结构）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanTemplate {
    pub id: Option<i64>,
    pub plan_name: String,
    pub task_type: String,
    pub plan_frequency: String,
    pub target_value: i64,
    pub reward_points: i64,
    pub penalty_points: i64,
    pub description: Option<String>,
    pub disabled: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl PlanTemplate {
    pub fn new(name: String) -> Self {
        Self {
            id: None,
            plan_name: name,
            task_type: "阅读".to_string(),
            plan_frequency: "每天".to_string(),
            target_value: 30,
            reward_points: 10,
            penalty_points: 0,
            description: None,
            disabled: false,
            created_at: None,
            updated_at: None,
        }
    }
}

/// 学习记录
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Study {
    pub id: Option<i64>,
    pub plan_id: Option<i64>,
    pub topic: String,
    pub duration: i64,
    pub note: Option<String>,
    pub created_at: Option<String>,
}

impl Study {
    pub fn new(topic: String) -> Self {
        Self {
            id: None,
            plan_id: None,
            topic,
            duration: 30,
            note: None,
            created_at: None,
        }
    }
}

/// 知识树节点（数据库表结构）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub id: Option<i64>,
    pub parent_id: Option<i64>,
    pub name: String,
    pub node_type: String,
    pub content: Option<String>,
    pub highlights: Option<String>,
    pub business_data: Option<String>,
    pub ref_id: Option<i64>,
    pub collapsed: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

impl TreeNode {
    pub fn new(name: String, node_type: String) -> Self {
        Self {
            id: None,
            parent_id: None,
            name,
            node_type,
            content: None,
            highlights: None,
            business_data: None,
            ref_id: None,
            collapsed: false,
            created_at: None,
            updated_at: None,
        }
    }
}

// ==================== API 请求/响应 ====================

/// API 响应包装
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(message),
        }
    }
}

/// 创建知识树节点请求（与前端字段完全匹配）
#[derive(Debug, Clone, Deserialize)]
pub struct CreateTreeNodeRequest {
    #[serde(rename = "parentId")]
    pub parent_id: Option<i64>,

    pub name: String,

    #[serde(rename = "nodeType")]
    pub node_type: NodeType,

    pub content: Option<String>,

    pub highlights: Option<Vec<HighlightData>>,

    #[serde(rename = "businessData")]
    pub business_data: Option<BusinessData>,
}

/// 创建节点结果
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNodeResult {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub node_type: String,
    pub content: Option<String>,
    pub highlights: Option<String>,
    pub business_data: Option<String>,
    pub ref_id: Option<i64>,
    pub collapsed: bool,
    pub created_at: String,
}

/// 更新知识树节点请求
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTreeNodeRequest {
    pub name: Option<String>,
    pub content: Option<String>,
    pub highlights: Option<Vec<HighlightData>>,
    pub collapsed: Option<bool>,
    pub business_data: Option<serde_json::Value>,
}

/// 创建计划模板请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateRequest {
    pub plan_name: String,
    pub task_type: String,
    pub plan_frequency: String,
    pub target_value: i64,
    pub reward_points: i64,
    pub penalty_points: i64,
    pub description: Option<String>,
}

/// 更新计划模板请求
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTemplateRequest {
    pub id: i64,
    pub template: PlanTemplate,
}

/// 创建学习记录请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudyRequest {
    pub plan_id: Option<i64>,
    pub topic: String,
    pub duration: i64,
    pub note: Option<String>,
}

// ==================== 错误类型 ====================

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CreateNodeError {
    #[error("验证失败: {0}")]
    Validation(String),

    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("序列化错误: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("业务处理错误: {0}")]
    Business(String),

    #[error("处理器未找到: {0:?}")]
    HandlerNotFound(NodeType),
}