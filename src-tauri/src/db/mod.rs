pub mod pomodoro;
pub mod global;
 mod schema;
pub mod memory;
pub mod mask;
// 保留这个模块

use crate::models::*;
use once_cell::sync::{OnceCell, Lazy};
use rusqlite::{params, Connection, Result as SqliteResult};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::collections::HashMap;
use crate::db::schema::init_schema;

// ========== 关键修改：使用 Arc<Mutex<Connection>> 以便共享 ==========
static DB_INSTANCE: OnceCell<Arc<Mutex<Connection>>> = OnceCell::new();

/// 获取数据库连接（返回 Arc<Mutex<Connection>>）
pub fn get_db() -> Result<Arc<Mutex<Connection>>, CreateNodeError> {
    DB_INSTANCE
        .get()
        .cloned()
        .ok_or_else(|| {
            CreateNodeError::Database(
                rusqlite::Error::InvalidPath(PathBuf::from("Database not initialized"))
            )
        })
}

/// 初始化数据库

pub fn init_db(app_dir: PathBuf) -> Result<Arc<Mutex<Connection>>, String> {
    let db_path = app_dir.join("app.db");
    println!("[DB] 数据库路径: {:?}", db_path);

    let conn = Connection::open(&db_path)
        .map_err(|e| format!("打开数据库失败: {}", e))?;

    // 初始化所有表结构
    init_schema(&conn)
        .map_err(|e| format!("初始化表结构失败: {}", e))?;

    // 包装成 Arc<Mutex<Connection>>
    let conn_arc = Arc::new(Mutex::new(conn));

    // 设置到 DB_INSTANCE
    DB_INSTANCE.set(conn_arc.clone())
        .map_err(|_| "数据库已初始化".to_string())?;

    println!("[DB] 数据库初始化完成");
    Ok(conn_arc)
}

// ==================== 业务处理器系统 ====================

/// 业务处理器 Trait
pub trait BusinessNodeHandler: Send + Sync {
    fn node_type(&self) -> NodeType;

    fn create_business_data(
        &self,
        tx: &rusqlite::Transaction,
        data: &BusinessData,
        node_name: &str,
    ) -> Result<i64, CreateNodeError>;

    fn serialize_business_data(&self, data: &BusinessData) -> Result<String, CreateNodeError> {
        serde_json::to_string(data)
            .map_err(|e| CreateNodeError::Serialization(e))
    }
}
/// 计划模板处理器
pub struct PlanTemplateHandler;

impl BusinessNodeHandler for PlanTemplateHandler {
    fn node_type(&self) -> NodeType {
        NodeType::Template
    }

    fn create_business_data(
        &self,
        tx: &rusqlite::Transaction,
        data: &BusinessData,
        _node_name: &str,
    ) -> Result<i64, CreateNodeError> {
        let template = match data {
            BusinessData::PlanTemplate(t) => t,
            _ => return Err(CreateNodeError::Business(
                "业务数据类型与节点类型不匹配".to_string()
            )),
        };

        println!("[PlanTemplateHandler] 创建计划: {}", template.plan_name);

        tx.execute(
            "INSERT INTO plans (
                plan_name, task_type, plan_frequency, target_value,
                reward_points, penalty_points, description, disabled
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                &template.plan_name,
                &template.task_type,
                &template.plan_frequency,
                template.target_value,
                template.reward_points,
                template.penalty_points,
                template.description,
                template.disabled,
            ],
        )?;

        let ref_id = tx.last_insert_rowid();
        println!("[PlanTemplateHandler] 创建成功, ref_id={}", ref_id);

        Ok(ref_id)
    }
}

/// 处理器注册表
pub struct HandlerRegistry {
    handlers: HashMap<NodeType, Arc<dyn BusinessNodeHandler>>,
}

impl HandlerRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            handlers: HashMap::new(),
        };
        // 注册内置处理器
        registry.register(Arc::new(PlanTemplateHandler));
        registry
    }

    pub fn register(&mut self, handler: Arc<dyn BusinessNodeHandler>) {
        self.handlers.insert(handler.node_type(), handler);
    }

    pub fn get(&self, node_type: &NodeType) -> Option<Arc<dyn BusinessNodeHandler>> {
        self.handlers.get(node_type).cloned()
    }
}

// 全局注册表
static HANDLER_REGISTRY: Lazy<HandlerRegistry> = Lazy::new(|| {
    HandlerRegistry::new()
});

// ==================== 节点创建核心逻辑 ====================

/// 验证创建请求
fn validate_create_request(req: &CreateTreeNodeRequest) -> Result<NodeTypeConfig, CreateNodeError> {
    let config = req.node_type.config();

    // 验证名称
    if req.name.trim().is_empty() {
        return Err(CreateNodeError::Validation(
            format!("{}名称不能为空", config.description)
        ));
    }

    // 验证父节点要求
    if config.requires_parent && req.parent_id.is_none() {
        return Err(CreateNodeError::Validation(
            format!("{}必须指定父文件夹", config.description)
        ));
    }

    // 验证业务数据要求
    if config.requires_business_data && req.business_data.is_none() {
        return Err(CreateNodeError::Validation(
            format!("{}必须提供业务数据", config.description)
        ));
    }

    Ok(config)
}

/// 构建节点数据（根据类型差异化处理）
fn build_node_data(
    req: &CreateTreeNodeRequest,
    config: &NodeTypeConfig,
    tx: &rusqlite::Transaction,
) -> Result<(Option<String>, Option<String>, Option<String>, Option<i64>), CreateNodeError> {
    match req.node_type {
        NodeType::Folder => {
            // 文件夹：极简数据
            Ok((None, None, None, None))
        }

        NodeType::Note => {
            // 笔记：处理内容和高亮
            let content = req.content.clone();

            let highlights_json = req.highlights.as_ref()
                .map(|h| serde_json::to_string(h))
                .transpose()?;

            Ok((content, highlights_json, None, None))
        }

        NodeType::Template => {
            // 模板：创建业务数据
            let handler = HANDLER_REGISTRY.get(&req.node_type)
                .ok_or(CreateNodeError::HandlerNotFound(req.node_type.clone()))?;

            let business_data = req.business_data.as_ref()
                .ok_or_else(|| CreateNodeError::Validation(
                    "Template类型必须提供business_data".to_string()
                ))?;

            // 创建plans记录，获取ref_id
            let ref_id = handler.create_business_data(tx, business_data, &req.name)?;

            // 序列化业务数据
            let business_json = handler.serialize_business_data(business_data)?;

            // Template的content可选
            let content = req.content.clone();

            Ok((content, None, Some(business_json), Some(ref_id)))
        }
    }
}

/// 创建知识树节点（主函数）
pub fn create_tree_node(request: CreateTreeNodeRequest) -> Result<CreateNodeResult, CreateNodeError> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let tx = conn.transaction()?;

    // 1. 验证请求
    let config = validate_create_request(&request)?;

    println!(
        "[CreateNode] 类型={:?}, 名称={}, 父节点={:?}",
        request.node_type, request.name, request.parent_id
    );

    // 2. 根据类型构建数据
    let (content, highlights, business_data, ref_id) =
        build_node_data(&request, &config, &tx)?;

    // 3. 插入tree_nodes表
    let node_type_str = request.node_type.as_str();

    tx.execute(
        "INSERT INTO tree_nodes (
            parent_id, name, node_type, content, highlights,
            business_data, ref_id, collapsed, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        params![
            request.parent_id,
            request.name.trim(),
            node_type_str,
            content,
            highlights,
            business_data,
            ref_id,
            false,
        ],
    )?;

    let new_node_id = tx.last_insert_rowid();

    // 4. 提交事务
    tx.commit()?;

    println!("[CreateNode] 成功创建节点 id={}, ref_id={:?}", new_node_id, ref_id);

    // 5. 构建返回结果
    Ok(CreateNodeResult {
        id: new_node_id,
        parent_id: request.parent_id,
        name: request.name,
        node_type: node_type_str.to_string(),
        content,
        highlights,
        business_data,
        ref_id,
        collapsed: false,
        created_at: chrono::Local::now().to_rfc3339(),
    })
}

// ==================== 其他数据库操作 ====================

/// 获取所有计划模板
pub fn get_templates() -> SqliteResult<Vec<PlanTemplate>> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    // ... 后续不变
    let mut stmt = conn.prepare(
        "SELECT id, plan_name, task_type, plan_frequency, target_value,
                reward_points, penalty_points, description, disabled,
                created_at, updated_at
         FROM plans ORDER BY created_at DESC",
    )?;

    let templates = stmt.query_map([], |row| {
        Ok(PlanTemplate {
            id: row.get(0)?,
            plan_name: row.get(1)?,
            task_type: row.get(2)?,
            plan_frequency: row.get(3)?,
            target_value: row.get(4)?,
            reward_points: row.get(5)?,
            penalty_points: row.get(6)?,
            description: row.get(7)?,
            disabled: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    })?;

    templates.collect()
}


/// 根据ID获取计划模板
pub fn get_template_by_id(id: i64) -> SqliteResult<Option<PlanTemplate>> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut stmt = conn.prepare(
        "SELECT id, plan_name, task_type, plan_frequency, target_value,
                reward_points, penalty_points, description, disabled,
                created_at, updated_at
         FROM plans WHERE id = ?1",
    )?;

    let result = stmt.query_row([id], |row| {
        Ok(PlanTemplate {
            id: row.get(0)?,
            plan_name: row.get(1)?,
            task_type: row.get(2)?,
            plan_frequency: row.get(3)?,
            target_value: row.get(4)?,
            reward_points: row.get(5)?,
            penalty_points: row.get(6)?,
            description: row.get(7)?,
            disabled: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    });

    match result {
        Ok(t) => Ok(Some(t)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

/// 创建计划模板
pub fn create_template(template: PlanTemplate) -> SqliteResult<i64> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    conn.execute(
        "INSERT INTO plans (plan_name, task_type, plan_frequency, target_value,
                           reward_points, penalty_points, description, disabled)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            template.plan_name,
            template.task_type,
            template.plan_frequency,
            template.target_value,
            template.reward_points,
            template.penalty_points,
            template.description,
            template.disabled
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// 更新计划模板
pub fn update_template(id: i64, template: PlanTemplate) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute(
        "UPDATE plans SET
            plan_name = ?1, task_type = ?2, plan_frequency = ?3,
            target_value = ?4, reward_points = ?5, penalty_points = ?6,
            description = ?7, disabled = ?8, updated_at = CURRENT_TIMESTAMP
         WHERE id = ?9",
        params![
            template.plan_name,
            template.task_type,
            template.plan_frequency,
            template.target_value,
            template.reward_points,
            template.penalty_points,
            template.description,
            template.disabled,
            id
        ],
    )?;
    Ok(rows)
}

/// 删除计划模板
pub fn delete_template(id: i64) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute("DELETE FROM plans WHERE id = ?1", params![id])?;
    Ok(rows)
}

/// 根据ref_id获取计划模板
pub fn get_plan_by_ref_id(ref_id: i64) -> SqliteResult<Option<PlanTemplate>> {
    get_template_by_id(ref_id)
}

/// 根据ref_id更新tree_nodes的business_data
pub fn update_tree_node_by_ref_id(ref_id: i64, business_data: serde_json::Value) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute(
        "UPDATE tree_nodes SET business_data = ?1, updated_at = CURRENT_TIMESTAMP WHERE ref_id = ?2",
        params![business_data.to_string(), ref_id],
    )?;
    Ok(rows)
}

// ==================== 学习记录操作 ====================

pub fn get_studies() -> SqliteResult<Vec<Study>> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut stmt = conn.prepare(
        "SELECT id, plan_id, topic, duration, note, created_at
         FROM studies ORDER BY created_at DESC",
    )?;

    let studies = stmt.query_map([], |row| {
        Ok(Study {
            id: row.get(0)?,
            plan_id: row.get(1)?,
            topic: row.get(2)?,
            duration: row.get(3)?,
            note: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;

    studies.collect()
}

pub fn create_study(study: Study) -> SqliteResult<i64> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    conn.execute(
        "INSERT INTO studies (plan_id, topic, duration, note)
         VALUES (?1, ?2, ?3, ?4)",
        params![study.plan_id, study.topic, study.duration, study.note],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_study(id: i64) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute("DELETE FROM studies WHERE id = ?1", params![id])?;
    Ok(rows)
}

// ==================== 知识树节点操作 ====================

pub fn get_tree_nodes() -> SqliteResult<Vec<TreeNode>> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, name, node_type, content, highlights,
                business_data, ref_id, collapsed, created_at, updated_at
         FROM tree_nodes ORDER BY created_at ASC",
    )?;

    let nodes = stmt.query_map([], |row| {
        Ok(TreeNode {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            name: row.get(2)?,
            node_type: row.get(3)?,
            content: row.get(4)?,
            highlights: row.get(5)?,
            business_data: row.get(6)?,
            ref_id: row.get(7)?,
            collapsed: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    })?;

    nodes.collect()
}

pub fn get_tree_node(id: i64) -> SqliteResult<TreeNode> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, name, node_type, content, highlights,
                business_data, ref_id, collapsed, created_at, updated_at
         FROM tree_nodes WHERE id = ?1",
    )?;

    let node = stmt.query_row([id], |row| {
        Ok(TreeNode {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            name: row.get(2)?,
            node_type: row.get(3)?,
            content: row.get(4)?,
            highlights: row.get(5)?,
            business_data: row.get(6)?,
            ref_id: row.get(7)?,
            collapsed: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    })?;

    Ok(node)
}

pub fn update_tree_node(id: i64, request: UpdateTreeNodeRequest) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;

    let mut updates = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(name) = request.name {
        updates.push("name = ?".to_string());
        params.push(Box::new(name));
    }

    if let Some(content) = request.content {
        updates.push("content = ?".to_string());
        params.push(Box::new(content));
    }
    println!("params==========={:?}",request.highlights);
    if let Some(highlights) = request.highlights {
        let highlights_json = serde_json::to_string(&highlights)
            .unwrap_or_else(|_| "[]".to_string());
        updates.push("highlights = ?".to_string());
        params.push(Box::new(highlights_json));
    }

    if let Some(collapsed) = request.collapsed {
        updates.push("collapsed = ?".to_string());
        params.push(Box::new(collapsed));
    }

    if let Some(business_data) = request.business_data {
        updates.push("business_data = ?".to_string());
        params.push(Box::new(business_data.to_string()));
    }

    if updates.is_empty() {
        return Ok(0);
    }

    updates.push("updated_at = CURRENT_TIMESTAMP".to_string());
    let sql = format!("UPDATE tree_nodes SET {} WHERE id = ?", updates.join(", "));
    params.push(Box::new(id));

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = conn.execute(&sql, param_refs.as_slice())?;

    Ok(rows)
}

pub fn update_tree_node_business_data(id: i64, business_data: serde_json::Value) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute(
        "UPDATE tree_nodes SET business_data = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![business_data.to_string(), id],
    )?;
    Ok(rows)
}

// pub fn delete_tree_node(id: i64) -> SqliteResult<usize> {
//     let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
//     let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
//     let tx = conn.transaction()?;
//
//     // 1. 递归获取所有需要删除的节点 ID（包括子节点）
//     let mut ids_to_delete = Vec::new();
//     collect_all_descendants(&tx, id, &mut ids_to_delete)?;
//     ids_to_delete.push(id); // 加上当前节点
//
//     println!("[delete_tree_node] 将要删除的节点: {:?}", ids_to_delete);
//
//     // 2. 收集所有需要删除的 ref_id
//     let mut ref_ids_to_delete = Vec::new();
//     for node_id in &ids_to_delete {
//         let ref_id: Option<i64> = tx.query_row(
//             "SELECT ref_id FROM tree_nodes WHERE id = ?1",
//             params![node_id],
//             |row| row.get(0)
//         ).ok();
//
//         if let Some(rid) = ref_id {
//             println!("[delete_tree_node] 节点 {} 有关联 plan, ref_id={}", node_id, rid);
//             ref_ids_to_delete.push(rid);
//         }
//     }
//
//     // 3. 先删除所有关联的 plans
//     for rid in ref_ids_to_delete {
//         tx.execute("DELETE FROM plans WHERE id = ?1", params![rid])?;
//     }
//
//     // 4. 删除所有 tree_nodes（使用 IN 语句一次性删除）
//     let placeholders: Vec<String> = ids_to_delete.iter().map(|_| "?".to_string()).collect();
//     let sql = format!("DELETE FROM tree_nodes WHERE id IN ({})", placeholders.join(","));
//     let params: Vec<&dyn rusqlite::ToSql> = ids_to_delete.iter()
//         .map(|id| id as &dyn rusqlite::ToSql)
//         .collect();
//     let rows = tx.execute(&sql, params.as_slice())?;
//
//     // 5. 提交事务
//     tx.commit()?;
//
//     Ok(rows)
// }
pub fn delete_tree_node(id: i64) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let tx = conn.transaction()?;

    // 1. 递归获取所有需要删除的节点 ID（包括子节点）
    let mut ids_to_delete = Vec::new();
    collect_all_descendants(&tx, id, &mut ids_to_delete)?;
    ids_to_delete.push(id); // 加上当前节点

    println!("[delete_tree_node] 将要删除的节点: {:?}", ids_to_delete);

    // 2. 收集所有需要删除的 ref_id（plans 表）和 plan_id（用于删除番茄钟）
    let mut ref_ids_to_delete = Vec::new();
    let mut plan_ids_for_pomodoro = Vec::new(); // 新增：用于删除番茄钟

    for node_id in &ids_to_delete {
        let (ref_id, node_type): (Option<i64>, String) = tx.query_row(
            "SELECT ref_id, node_type FROM tree_nodes WHERE id = ?1",
            params![node_id],
            |row| Ok((row.get(0)?, row.get(1)?))
        ).unwrap_or((None, String::new()));

        if let Some(rid) = ref_id {
            println!("[delete_tree_node] 节点 {} 有关联 plan, ref_id={}", node_id, rid);
            ref_ids_to_delete.push(rid);
            // 如果是 template 类型，记录 plan_id 用于删除番茄钟
            if node_type == "template" {
                plan_ids_for_pomodoro.push(rid);
            }
        }
    }

    // 3. 删除番茄钟配置（通过 plan_id 关联）- 新增
    for plan_id in &plan_ids_for_pomodoro {
        println!("[delete_tree_node] 删除 plan_id={} 的番茄钟配置", plan_id);

        // 先删除番茄钟记录（外键约束）
        tx.execute(
            "DELETE FROM pomodoro_records WHERE config_id IN
             (SELECT id FROM pomodoro_configs WHERE plan_id = ?1)",
            params![plan_id]
        )?;

        // 再删除番茄钟配置
        tx.execute(
            "DELETE FROM pomodoro_configs WHERE plan_id = ?1",
            params![plan_id]
        )?;

        // 删除每日统计
        tx.execute(
            "DELETE FROM pomodoro_daily_stats WHERE plan_id = ?1",
            params![plan_id]
        )?;
    }

    // 4. 删除 plans 表
    for rid in ref_ids_to_delete {
        tx.execute("DELETE FROM plans WHERE id = ?1", params![rid])?;
    }

    // 5. 删除记忆系统相关数据（高亮、记忆单元等）- 新增
    for node_id in &ids_to_delete {
        // 删除 review_logs（通过 memory_units 关联）
        tx.execute(
            "DELETE FROM review_logs WHERE unit_id IN
             (SELECT id FROM memory_units WHERE node_id = ?1)",
            params![node_id]
        )?;

        // 删除 memory_units
        tx.execute(
            "DELETE FROM memory_units WHERE node_id = ?1",
            params![node_id]
        )?;

        // 删除 highlights
        tx.execute(
            "DELETE FROM highlights WHERE node_id = ?1",
            params![node_id]
        )?;

        // 删除 plan_note_links
        tx.execute(
            "DELETE FROM plan_note_links WHERE node_id = ?1",
            params![node_id]
        )?;
    }

    // 6. 删除 tree_nodes（使用 IN 语句一次性删除）
    let placeholders: Vec<String> = ids_to_delete.iter().map(|_| "?".to_string()).collect();
    let sql = format!("DELETE FROM tree_nodes WHERE id IN ({})", placeholders.join(","));
    let params: Vec<&dyn rusqlite::ToSql> = ids_to_delete.iter()
        .map(|id| id as &dyn rusqlite::ToSql)
        .collect();
    let rows = tx.execute(&sql, params.as_slice())?;

    // 7. 提交事务
    tx.commit()?;

    Ok(rows)
}
/// 递归收集所有后代节点 ID
fn collect_all_descendants(tx: &rusqlite::Transaction, parent_id: i64, result: &mut Vec<i64>) -> SqliteResult<()> {
    let mut stmt = tx.prepare("SELECT id FROM tree_nodes WHERE parent_id = ?1")?;
    let child_ids: Vec<i64> = stmt.query_map(params![parent_id], |row| {
        row.get(0)
    })?.filter_map(|r| r.ok()).collect();

    for child_id in child_ids {
        result.push(child_id);
        // 递归收集这个子节点的后代
        collect_all_descendants(tx, child_id, result)?;
    }

    Ok(())
}

pub fn move_tree_node(id: i64, parent_id: Option<i64>) -> SqliteResult<usize> {
    let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let rows = conn.execute(
        "UPDATE tree_nodes SET parent_id = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![parent_id, id],
    )?;
    Ok(rows)
}