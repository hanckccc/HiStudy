// src/db/schema.rs
use rusqlite::{params, Connection, Result};

/// 初始化所有数据库表
pub fn init_schema(conn: &Connection) -> Result<()> {
    // 迁移旧表（如果存在）
    // migrate_daily_stats_table(conn)?;

    // 开启外键约束
    conn.execute("PRAGMA foreign_keys = ON", [])?;

    // 1. 计划模板表（plans）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS plans (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            plan_name TEXT NOT NULL,
            task_type TEXT NOT NULL,
            plan_frequency TEXT NOT NULL,
            target_value INTEGER NOT NULL DEFAULT 30,
            reward_points INTEGER NOT NULL DEFAULT 10,
            penalty_points INTEGER NOT NULL DEFAULT 0,
            description TEXT,
            disabled BOOLEAN DEFAULT 0,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    // 2. 学习记录表（studies）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS studies (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            plan_id INTEGER,
            topic TEXT NOT NULL,
            duration INTEGER NOT NULL,
            note TEXT,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE SET NULL
        )",
        [],
    )?;

    // 3. 知识树节点表（tree_nodes）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tree_nodes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            parent_id INTEGER,
            name TEXT NOT NULL,
            node_type TEXT NOT NULL,
            content TEXT,
            highlights TEXT,
            business_data TEXT,
            ref_id INTEGER,
            collapsed BOOLEAN DEFAULT 0,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (parent_id) REFERENCES tree_nodes(id) ON DELETE CASCADE,
            FOREIGN KEY (ref_id) REFERENCES plans(id) ON DELETE SET NULL
        )",
        [],
    )?;

    // 4. 番茄钟配置表
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pomodoro_configs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            plan_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            type TEXT NOT NULL CHECK(type IN ('study', 'sport', 'meditation', 'other')),
            duration INTEGER DEFAULT 25,
            break_duration INTEGER DEFAULT 5,
            use_default_music BOOLEAN DEFAULT 1,
            music_url TEXT,
            sort_order INTEGER DEFAULT 0,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 5. 番茄钟记录表（新增 phase 字段）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pomodoro_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            config_id INTEGER NOT NULL,
            plan_id INTEGER,
            duration INTEGER NOT NULL,
            target_duration INTEGER NOT NULL,
            status TEXT NOT NULL CHECK(status IN ('completed', 'interrupted', 'cancelled')),
            phase TEXT DEFAULT 'focus' CHECK(phase IN ('focus', 'short_break', 'long_break', 'unknown')),
            started_at TEXT NOT NULL,
            ended_at TEXT,
            note TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (config_id) REFERENCES pomodoro_configs(id) ON DELETE SET NULL,
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE SET NULL
        )",
        [],
    )?;

    // 6. 番茄钟每日统计表
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pomodoro_daily_stats (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        date TEXT NOT NULL,
        plan_id INTEGER,
        total_count INTEGER DEFAULT 0,
        total_minutes INTEGER DEFAULT 0,
        interrupted_count INTEGER DEFAULT 0,
        updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
        UNIQUE(date, plan_id),
        FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE
    )",
        [],
    )?;

    // 创建索引
    create_indexes(conn)?;

    // 迁移：为已存在的表添加 phase 字段
    migrate_add_phase_column(conn)?;
    // init_schema(&conn)?;           // 现有表
    init_memory_tables(&conn)?;    // 新增记忆系统表
    migrate_highlights_to_table(&conn)?; // 迁移旧数据
    init_mask_tables(&conn)?;
    println!("[Schema] 所有表结构初始化完成");
    Ok(())
}

fn create_indexes(conn: &Connection) -> Result<()> {
    // 番茄钟相关索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pomodoro_configs_plan ON pomodoro_configs(plan_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pomodoro_records_date ON pomodoro_records(date(started_at))",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pomodoro_records_config ON pomodoro_records(config_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pomodoro_records_phase ON pomodoro_records(phase)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_pomodoro_daily_stats_plan ON pomodoro_daily_stats(plan_id)",
        [],
    )?;

    // 其他索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_plans_disabled ON plans(disabled)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_tree_nodes_parent ON tree_nodes(parent_id)",
        [],
    )?;

    Ok(())
}

/// 迁移：为已存在的 pomodoro_records 表添加 phase 字段
fn migrate_add_phase_column(conn: &Connection) -> Result<()> {
    // 检查 phase 列是否存在
    let column_exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('pomodoro_records') WHERE name = 'phase'",
        [],
        |row| row.get(0),
    ).unwrap_or(0) > 0;

    if !column_exists {
        println!("[Schema] 迁移：为 pomodoro_records 表添加 phase 字段");
        conn.execute(
            "ALTER TABLE pomodoro_records ADD COLUMN phase TEXT DEFAULT 'focus'",
            [],
        )?;
        // 更新现有记录的 phase 为 focus
        conn.execute(
            "UPDATE pomodoro_records SET phase = 'focus' WHERE phase IS NULL",
            [],
        )?;
    }

    Ok(())
}

// src/db/schema.rs
/// 迁移：修复 pomodoro_daily_stats 表的主键
fn migrate_daily_stats_table(conn: &Connection) -> Result<()> {
    // 检查表是否存在
    let table_exists: bool = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='pomodoro_daily_stats'",
        [],
        |row| row.get(0),
    ).unwrap_or(0) > 0;

    if !table_exists {
        return Ok(()); // 新表会自动创建
    }

    // 检查是否需要迁移（看是否有 id 列）
    let has_id_column: bool = conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info('pomodoro_daily_stats') WHERE name = 'id'",
        [],
        |row| row.get(0),
    ).unwrap_or(0) > 0;

    if has_id_column {
        // 已经有新结构，检查是否有 UNIQUE 约束
        let has_unique: bool = conn.query_row(
            "SELECT COUNT(*) FROM pragma_index_list('pomodoro_daily_stats')
             WHERE name LIKE '%unique%' OR origin = 'u'",
            [],
            |row| row.get(0),
        ).unwrap_or(0) > 0;

        if has_unique {
            return Ok(()); // 已经迁移过
        }
    }

    println!("[Schema] 迁移：重建 pomodoro_daily_stats 表");

    // 备份旧数据
    conn.execute(
        "CREATE TABLE pomodoro_daily_stats_backup AS SELECT * FROM pomodoro_daily_stats",
        [],
    )?;

    // 删除旧表
    conn.execute("DROP TABLE pomodoro_daily_stats", [])?;

    // 创建新表（使用新的主键结构）
    conn.execute(
        "CREATE TABLE pomodoro_daily_stats (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            plan_id INTEGER,
            total_count INTEGER DEFAULT 0,
            total_minutes INTEGER DEFAULT 0,
            interrupted_count INTEGER DEFAULT 0,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(date, plan_id),
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 恢复数据（合并重复项）
    conn.execute(
        "INSERT INTO pomodoro_daily_stats (date, plan_id, total_count, total_minutes, interrupted_count, updated_at)
         SELECT date, plan_id,
                SUM(total_count),
                SUM(total_minutes),
                SUM(interrupted_count),
                MAX(updated_at)
         FROM pomodoro_daily_stats_backup
         GROUP BY date, plan_id",
        [],
    )?;

    // 删除备份表
    conn.execute("DROP TABLE pomodoro_daily_stats_backup", [])?;

    println!("[Schema] 迁移完成");
    Ok(())
}
/// 初始化记忆系统表（P0核心）
pub fn init_memory_tables(conn: &Connection) -> Result<()> {
    println!("[Schema] 初始化记忆系统表...");

    // 1. highlights表（替代tree_nodes.highlights JSON字段）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS highlights (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            node_id INTEGER NOT NULL,
            text TEXT NOT NULL,
            color TEXT NOT NULL CHECK(color IN ('yellow', 'green', 'red', 'blue')),
            context_before TEXT,
            context_after TEXT,
            start_pos INTEGER,
            end_pos INTEGER,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (node_id) REFERENCES tree_nodes(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 2. memory_units表（核心记忆单元）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS memory_units (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            highlight_id INTEGER NOT NULL,
            node_id INTEGER NOT NULL,
            plan_id INTEGER,

            question TEXT NOT NULL,
            answer TEXT NOT NULL,
            full_context TEXT,

            source_color TEXT NOT NULL,
            ai_generated BOOLEAN DEFAULT 0,
            ai_variant_of INTEGER,

            interval_days INTEGER DEFAULT 1,
            repetition_count INTEGER DEFAULT 0,
            ease_factor REAL DEFAULT 2.5,
            next_review_at TIMESTAMP NOT NULL,
            last_review_at TIMESTAMP,

            status TEXT DEFAULT 'new' CHECK(status IN ('new', 'learning', 'review', 'mastered', 'lapsed')),

            total_reviews INTEGER DEFAULT 0,
            correct_streak INTEGER DEFAULT 0,
            max_streak INTEGER DEFAULT 0,
            avg_response_ms INTEGER,

            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (highlight_id) REFERENCES highlights(id) ON DELETE CASCADE,
            FOREIGN KEY (node_id) REFERENCES tree_nodes(id) ON DELETE CASCADE,
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE SET NULL
        )",
        [],
    )?;

    // 3. review_logs表（复习记录）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS review_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            unit_id INTEGER NOT NULL,
            session_id TEXT NOT NULL,

            presented_at TIMESTAMP NOT NULL,
            revealed_at TIMESTAMP,
            rated_at TIMESTAMP NOT NULL,

            response_time_ms INTEGER,
            quality_score INTEGER CHECK(quality_score BETWEEN 0 AND 5),

            previous_interval INTEGER,
            new_interval INTEGER,
            previous_ease REAL,
            new_ease REAL,
            previous_status TEXT,
            new_status TEXT,

            pomodoro_session_id INTEGER,

            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (unit_id) REFERENCES memory_units(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 4. plan_note_links表（计划-笔记关联）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS plan_note_links (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            plan_id INTEGER NOT NULL,
            node_id INTEGER NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(plan_id, node_id),
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE,
            FOREIGN KEY (node_id) REFERENCES tree_nodes(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 5. review_sessions表（复习会话）
    conn.execute(
        "CREATE TABLE IF NOT EXISTS review_sessions (
            id TEXT PRIMARY KEY,
            plan_id INTEGER,
            started_at TIMESTAMP NOT NULL,
            ended_at TIMESTAMP,

            total_units INTEGER DEFAULT 0,
            completed_units INTEGER DEFAULT 0,
            correct_count INTEGER DEFAULT 0,
            hard_count INTEGER DEFAULT 0,
            total_time_ms INTEGER,

            linked_pomodoro_config_id INTEGER,

            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE SET NULL
        )",
        [],
    )?;

    // 创建索引
    create_memory_indexes(conn)?;

    println!("[Schema] 记忆系统表初始化完成");
    Ok(())
}

fn create_memory_indexes(conn: &Connection) -> Result<()> {
    // highlights索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_highlights_node ON highlights(node_id)",
        [],
    )?;

    // memory_units核心索引（SRS调度）
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_memory_units_review
         ON memory_units(next_review_at, status, plan_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_memory_units_node
         ON memory_units(node_id, status)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_memory_units_highlight
         ON memory_units(highlight_id)",
        [],
    )?;

    // review_logs索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_review_logs_unit
         ON review_logs(unit_id, rated_at)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_review_logs_session
         ON review_logs(session_id)",
        [],
    )?;

    // plan_note_links索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_plan_note_links_plan
         ON plan_note_links(plan_id)",
        [],
    )?;
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_plan_note_links_node
         ON plan_note_links(node_id)",
        [],
    )?;

    Ok(())
}

/// 迁移：将tree_nodes.highlights JSON迁移到新表
pub fn migrate_highlights_to_table(conn: &Connection) -> Result<()> {
    // 检查是否已有数据
    let count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM highlights",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    if count > 0 {
        println!("[Migration] highlights表已有{}条数据，跳过迁移", count);
        return Ok(());
    }

    println!("[Migration] 开始迁移旧版highlights数据...");

    // 获取所有有highlights的节点
    let mut stmt = conn.prepare(
        "SELECT id, content, highlights FROM tree_nodes
         WHERE highlights IS NOT NULL
         AND highlights != ''
         AND highlights != '[]'"
    )?;

    #[derive(serde::Deserialize)]
    struct OldHighlight {
        text: String,
        color: String,
        #[serde(default)]
        timestamp: Option<String>,
    }

    let nodes: Vec<(i64, String, String)> = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut migrated = 0;
    for (node_id, content, highlights_json) in nodes {
        // 尝试解析JSON
        if let Ok(highlights) = serde_json::from_str::<Vec<OldHighlight>>(&highlights_json) {
            for h in highlights {
                // 计算上下文
                let start_pos = content.find(&h.text);
                let context_before = start_pos.map(|pos| {
                    content[..pos].chars().rev().take(50).collect::<String>().chars().rev().collect::<String>()
                });
                let context_after = start_pos.map(|pos| {
                    let end = pos + h.text.len();
                    content[end..].chars().take(50).collect::<String>()
                });

                conn.execute(
                    "INSERT INTO highlights (node_id, text, color, context_before, context_after, start_pos, end_pos, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        node_id,
                        h.text,
                        h.color,
                        context_before,
                        context_after,
                        start_pos.map(|p| p as i32),
                        start_pos.map(|p| (p + h.text.len()) as i32),
                        h.timestamp.unwrap_or_else(|| "2024-01-01T00:00:00Z".to_string()),
                    ],
                )?;
                migrated += 1;
            }
        }
    }

    println!("[Migration] 成功迁移 {} 个高亮数据", migrated);
    Ok(())
}

/// 初始化遮罩表
pub fn init_mask_tables(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS masks (
            id TEXT PRIMARY KEY,
            node_id INTEGER NOT NULL,
            x REAL NOT NULL,
            y REAL NOT NULL,
            width REAL NOT NULL,
            height REAL NOT NULL,
            color TEXT NOT NULL CHECK(color IN ('yellow', 'green', 'red', 'blue')),
            text TEXT,
            revealed BOOLEAN DEFAULT 0,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (node_id) REFERENCES tree_nodes(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // 创建索引
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_masks_node ON masks(node_id)",
        [],
    )?;

    Ok(())
}