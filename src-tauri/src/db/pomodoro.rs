// src/db/pomodoro.rs
use rusqlite::{params, Connection, OptionalExtension};
use chrono::{DateTime, Utc, Local, NaiveDate};
use crate::db::global::get_global_db;
use crate::models::pomodoro::*;
use crate::db::{get_db, SqliteResult as Result};
use crate::with_db;  // 引入宏

pub struct PomodoroDb;

impl PomodoroDb {
    // ==================== 配置管理 ====================

    pub fn get_configs_by_plan(plan_id: i64) -> Result<Vec<PomodoroConfig>> {
        // 使用统一的 get_db()
        let db = get_db().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库未初始化".to_string())
        })?;

        let conn = db.lock().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库锁获取失败".to_string())
        })?;

        let mut stmt = conn.prepare(
            "SELECT id, plan_id, name, type, duration, break_duration,
                    use_default_music, music_url, sort_order, created_at, updated_at
             FROM pomodoro_configs
             WHERE plan_id = ?1
             ORDER BY sort_order ASC, id ASC"
        )?;

        let configs = stmt.query_map(params![plan_id], |row| {
            Ok(PomodoroConfig {
                id: row.get(0)?,
                plan_id: row.get(1)?,
                name: row.get(2)?,
                pomodoro_type: Self::parse_type(&row.get::<_, String>(3)?),
                duration: row.get(4)?,
                break_duration: row.get(5)?,
                use_default_music: row.get(6)?,
                music_url: row.get(7)?,
                sort_order: row.get(8)?,
                created_at: Self::parse_datetime(&row.get::<_, String>(9)?),
                updated_at: Self::parse_datetime(&row.get::<_, String>(10)?),
            })
        })?.collect::<Result<Vec<_>>>()?;

        Ok(configs)
    }

    /// 获取单个配置
    pub fn get_config_by_id(id: i64) -> Result<Option<PomodoroConfig>> {
        let db = get_db().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库未初始化".to_string())
        })?;

        let conn = db.lock().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库锁获取失败".to_string())
        })?;

        let mut stmt = conn.prepare(
            "SELECT id, plan_id, name, type, duration, break_duration,
                    use_default_music, music_url, sort_order, created_at, updated_at
             FROM pomodoro_configs
             WHERE id = ?1"
        )?;

        let result = stmt.query_row(params![id], |row| {
            Ok(PomodoroConfig {
                id: row.get(0)?,
                plan_id: row.get(1)?,
                name: row.get(2)?,
                pomodoro_type: Self::parse_type(&row.get::<_, String>(3)?),
                duration: row.get(4)?,
                break_duration: row.get(5)?,
                use_default_music: row.get(6)?,
                music_url: row.get(7)?,
                sort_order: row.get(8)?,
                created_at: Self::parse_datetime(&row.get::<_, String>(9)?),
                updated_at: Self::parse_datetime(&row.get::<_, String>(10)?),
            })
        }).optional()?;

        Ok(result)
    }

    /// 创建配置
    pub fn create_config(req: &CreatePomodoroConfig) -> Result<i64> {
        let db = get_db().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库未初始化".to_string())
        })?;

        let conn = db.lock().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库锁获取失败".to_string())
        })?;

        // 检查是否超过4个限制
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM pomodoro_configs WHERE plan_id = ?1",
            params![req.plan_id],
            |row| row.get(0),
        )?;

        if count >= 4 {
            return Err(rusqlite::Error::InvalidParameterName(
                "每个计划最多只能创建4个番茄钟".to_string()
            ));
        }

        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO pomodoro_configs
             (plan_id, name, type, duration, break_duration, use_default_music, music_url, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
            params![
                req.plan_id,
                req.name,
                req.pomodoro_type.as_str(),
                req.duration,
                req.break_duration,
                req.use_default_music,
                req.music_url,
                count,
                now,
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// 更新配置
    pub fn update_config(id: i64, req: &UpdatePomodoroConfig) -> Result<usize> {
        let db = get_db().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库未初始化".to_string())
        })?;

        let conn = db.lock().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库锁获取失败".to_string())
        })?;

        let mut fields = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(name) = &req.name {
            fields.push("name = ?");
            params.push(Box::new(name.clone()));
        }
        if let Some(duration) = req.duration {
            fields.push("duration = ?");
            params.push(Box::new(duration));
        }
        if let Some(break_duration) = req.break_duration {
            fields.push("break_duration = ?");
            params.push(Box::new(break_duration));
        }
        if let Some(use_default) = req.use_default_music {
            fields.push("use_default_music = ?");
            params.push(Box::new(use_default));
        }
        if let Some(music_url) = &req.music_url {
            fields.push("music_url = ?");
            params.push(Box::new(music_url.clone()));
        }
        if let Some(sort_order) = req.sort_order {
            fields.push("sort_order = ?");
            params.push(Box::new(sort_order));
        }

        if fields.is_empty() {
            return Ok(0);
        }

        fields.push("updated_at = ?");
        params.push(Box::new(Utc::now().to_rfc3339()));

        let sql = format!(
            "UPDATE pomodoro_configs SET {} WHERE id = ?",
            fields.join(", ")
        );
        params.push(Box::new(id));

        let param_refs: Vec<&dyn rusqlite::ToSql> = params
            .iter()
            .map(|p| p.as_ref())
            .collect();

        conn.execute(&sql, &*param_refs)
    }

    /// 删除配置
    pub fn delete_config(id: i64) -> Result<usize> {
        let db = get_db().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库未初始化".to_string())
        })?;

        let mut conn = db.lock().map_err(|_| {
            rusqlite::Error::InvalidParameterName("数据库锁获取失败".to_string())
        })?;

        // 使用事务确保原子性
        let tx = conn.transaction()?;

        // 2. 先删除关联的记录（历史数据）
        tx.execute("DELETE FROM pomodoro_records WHERE config_id = ?1", params![id])?;

        // 3. 最后删除配置
        let rows = tx.execute("DELETE FROM pomodoro_configs WHERE id = ?1", params![id])?;

        tx.commit()?;
        Ok(rows)
    }

    /// 更新排序
    pub fn update_sort_order(conn: &Connection, id: i64, new_order: i32) -> Result<usize> {
        conn.execute(
            "UPDATE pomodoro_configs SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_order, Utc::now().to_rfc3339(), id],
        )
    }

    // ==================== 记录管理 ====================

    /// 创建执行记录（支持 phase 字段）
    pub fn create_record(conn: &Connection, record: &PomodoroRecord) -> Result<i64> {
        conn.execute(
            "INSERT INTO pomodoro_records
             (config_id, plan_id, duration, target_duration, status, started_at, ended_at, note, phase)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                record.config_id,
                record.plan_id,
                record.duration,
                record.target_duration,
                match record.status {
                    RecordStatus::Completed => "completed",
                    RecordStatus::Interrupted => "interrupted",
                    RecordStatus::Cancelled => "cancelled",
                },
                record.started_at.to_rfc3339(),
                record.ended_at.map(|t| t.to_rfc3339()),
                record.note,
                record.phase.as_deref(),  // 新增 phase 字段
            ],
        )?;

        let record_id = conn.last_insert_rowid();

        // 更新每日统计
        Self::upsert_daily_stats(conn, record.plan_id, record)?;

        Ok(record_id)
    }

    /// 更新或插入每日统计
    fn upsert_daily_stats(
        conn: &Connection,
        plan_id: Option<i64>,
        record: &PomodoroRecord
    ) -> Result<()> {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let is_completed = matches!(record.status, RecordStatus::Completed);
        let minutes = record.duration / 60;
        let is_interrupted = matches!(record.status, RecordStatus::Interrupted);

        // 使用 INSERT OR REPLACE 处理冲突
        conn.execute(
            "INSERT INTO pomodoro_daily_stats (date, plan_id, total_count, total_minutes, interrupted_count, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, CURRENT_TIMESTAMP)
         ON CONFLICT(date, plan_id) DO UPDATE SET
            total_count = total_count + ?3,
            total_minutes = total_minutes + ?4,
            interrupted_count = interrupted_count + ?5,
            updated_at = CURRENT_TIMESTAMP",
            params![
            today,
            plan_id,
            if is_completed { 1 } else { 0 },
            if is_completed { minutes } else { 0 },
            if is_interrupted { 1 } else { 0 },
        ],
        )?;
        println!("[upsert_daily_stats] Input: status={:?}, duration={}, is_completed={}, minutes={}",
                 record.status, record.duration, is_completed, minutes);
        Ok(())
    }

    /// 获取今日记录（支持 phase 字段）
    pub fn get_today_records(plan_id: Option<i64>) -> Result<Vec<PomodoroRecord>> {
        let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
        let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
        let today = Local::now().format("%Y-%m-%d").to_string();

        let (sql, params): (&str, Vec<Box<dyn rusqlite::ToSql>>) = if let Some(pid) = plan_id {
            (
                "SELECT id, config_id, plan_id, duration, target_duration, status,
                        started_at, ended_at, note, phase
                 FROM pomodoro_records
                 WHERE date(started_at) = ?1 AND plan_id = ?2
                 ORDER BY started_at DESC",
                vec![Box::new(today), Box::new(pid)]
            )
        } else {
            (
                "SELECT id, config_id, plan_id, duration, target_duration, status,
                        started_at, ended_at, note, phase
                 FROM pomodoro_records
                 WHERE date(started_at) = ?1
                 ORDER BY started_at DESC",
                vec![Box::new(today)]
            )
        };

        let mut stmt = conn.prepare(sql)?;
        let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let records = stmt.query_map(&*param_refs, |row| {
            Ok(PomodoroRecord {
                id: row.get(0)?,
                config_id: row.get(1)?,
                plan_id: row.get(2)?,
                duration: row.get(3)?,
                target_duration: row.get(4)?,
                status: Self::parse_record_status(&row.get::<_, String>(5)?),
                started_at: Self::parse_datetime(&row.get::<_, String>(6)?),
                ended_at: row.get::<_, Option<String>>(7)?.map(|s| Self::parse_datetime(&s)),
                note: row.get(8)?,
                phase: row.get(9)?,  // 新增 phase 字段
            })
        })?.collect::<Result<Vec<_>>>()?;

        Ok(records)
    }

    // ==================== 统计查询 ====================

    /// 获取计划统计
    pub fn get_plan_stats(plan_id: i64) -> Result<PlanPomodoroStats> {
        let db = get_db().map_err(|_| rusqlite::Error::InvalidQuery)?;
        let mut conn = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
        let today = Local::now().format("%Y-%m-%d").to_string();

        // 获取计划名称
        let plan_name: String = conn.query_row(
            "SELECT plan_name
            FROM plans WHERE id = ?1",
            params![plan_id],
            |row| row.get(0),
        )?;

        // 当前激活配置数
        let active_configs: i32 = conn.query_row(
            "SELECT COUNT(*)
            FROM pomodoro_configs WHERE plan_id = ?1",
            params![plan_id],
            |row| row.get(0),
        )?;

        // 今日数据
        let (today_completed, today_minutes): (i32, i32) = conn.query_row(
            "SELECT
                    COALESCE(total_count, 0), COALESCE(total_minutes, 0)
                    FROM pomodoro_daily_stats
                    WHERE date = ?1 AND plan_id = ?2",
            params![today, plan_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap_or((0, 0));

        // 本周数据（最近7天）
        let week_completed: i32 = conn.query_row(
            "SELECT
                    COALESCE(SUM(total_count), 0)
             FROM pomodoro_daily_stats
             WHERE plan_id = ?1 AND date >= date('now', '-7 days')",
            params![plan_id],
            |row| row.get(0),
        )?;

        // 总计数据
        let (total_completed, total_minutes): (i32, i32) = conn.query_row(
            "SELECT
                    COALESCE(SUM(total_count), 0), COALESCE(SUM(total_minutes), 0)
                FROM pomodoro_daily_stats
                WHERE plan_id = ?1",
            params![plan_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        // 连续天数
        let streak_days = Self::calculate_streak(&*conn, plan_id)?;

        Ok(PlanPomodoroStats {
            plan_id,
            plan_name,
            today_completed,
            today_minutes,
            total_completed: total_completed,
            total_minutes: total_minutes,
            active_configs,
            week_completed,
            streak_days,
        })
    }

    /// 获取今日概览（所有计划）
    pub fn get_today_overview(conn: &Connection) -> Result<TodayOverview> {
        let today = Local::now().format("%Y-%m-%d").to_string();

        let (total_pomos, total_minutes): (i32, i32) = conn.query_row(
            "SELECT COALESCE(SUM(total_count), 0), COALESCE(SUM(total_minutes), 0)
             FROM pomodoro_daily_stats
             WHERE date = ?1",
            params![today],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let completed_plans: i32 = conn.query_row(
            "SELECT COUNT(DISTINCT plan_id)
             FROM pomodoro_daily_stats
             WHERE date = ?1 AND total_count > 0",
            params![today],
            |row| row.get(0),
        )?;

        Ok(TodayOverview {
            total_pomodoros: total_pomos,
            total_minutes,
            completed_plans,
        })
    }

    /// 获取某段时间的每日统计
    pub fn get_daily_stats(
        conn: &Connection,
        plan_id: i64,
        start_date: &str,
        end_date: &str
    ) -> Result<Vec<DailyStat>> {
        let mut stmt = conn.prepare(
            "SELECT date, total_count, total_minutes, interrupted_count
             FROM pomodoro_daily_stats
             WHERE plan_id = ?1 AND date BETWEEN ?2 AND ?3
             ORDER BY date ASC"
        )?;

        let stats = stmt.query_map(
            params![plan_id, start_date, end_date],
            |row| {
                Ok(DailyStat {
                    date: row.get(0)?,
                    total_count: row.get(1)?,
                    total_minutes: row.get(2)?,
                    interrupted_count: row.get(3)?,
                })
            }
        )?.collect::<Result<Vec<_>>>()?;

        Ok(stats)
    }

    /// 获取最近N条记录（支持 phase 字段）
    pub fn get_recent_records(conn: &Connection, plan_id: i64, limit: i32) -> Result<Vec<PomodoroRecord>> {
        let mut stmt = conn.prepare(
            "SELECT r.id, r.config_id, r.plan_id, r.duration, r.target_duration,
                    r.status, r.started_at, r.ended_at, r.note, r.phase
             FROM pomodoro_records r
             WHERE r.plan_id = ?1
             ORDER BY r.started_at DESC
             LIMIT ?2"
        )?;

        let records = stmt.query_map(params![plan_id, limit], |row| {
            Ok(PomodoroRecord {
                id: row.get(0)?,
                config_id: row.get(1)?,
                plan_id: row.get(2)?,
                duration: row.get(3)?,
                target_duration: row.get(4)?,
                status: Self::parse_record_status(&row.get::<_, String>(5)?),
                started_at: Self::parse_datetime(&row.get::<_, String>(6)?),
                ended_at: row.get::<_, Option<String>>(7)?.map(|s| Self::parse_datetime(&s)),
                note: row.get(8)?,
                phase: row.get(9)?,  // 新增 phase 字段
            })
        })?.collect::<Result<Vec<_>>>()?;

        Ok(records)
    }

    // ==================== 辅助方法 ====================

    /// 计算连续打卡天数
    fn calculate_streak(conn: &Connection, plan_id: i64) -> Result<i32> {
        let mut streak = 0;
        let mut check_date = Local::now().date_naive();

        loop {
            let count: i32 = conn.query_row(
                "SELECT COALESCE(total_count, 0)
                 FROM pomodoro_daily_stats
                 WHERE date = ?1 AND plan_id = ?2",
                params![check_date.to_string(), plan_id],
                |row| row.get(0),
            ).unwrap_or(0);

            if count > 0 {
                streak += 1;
                // 前一天
                check_date = check_date.pred_opt().unwrap_or(check_date);
            } else {
                // 如果是今天没数据，继续检查昨天（允许今天还没开始）
                if check_date == Local::now().date_naive() && streak == 0 {
                    check_date = check_date.pred_opt().unwrap_or(check_date);
                    continue;
                }
                break;
            }
        }

        Ok(streak)
    }

    /// 更新每日统计（内部方法）
    fn update_daily_stats(conn: &Connection, plan_id: Option<i64>, record: &PomodoroRecord) -> Result<()> {
        let today = Local::now().format("%Y-%m-%d").to_string();
        let is_completed = matches!(record.status, RecordStatus::Completed);
        let minutes = record.duration / 60;
        let is_interrupted = matches!(record.status, RecordStatus::Interrupted);

        conn.execute(
            "INSERT INTO pomodoro_daily_stats (date, plan_id, total_count, total_minutes, interrupted_count)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(date, plan_id) DO UPDATE SET
                total_count = total_count + ?3,
                total_minutes = total_minutes + ?4,
                interrupted_count = interrupted_count + ?5,
                updated_at = CURRENT_TIMESTAMP",
            params![
                today,
                plan_id,
                if is_completed { 1 } else { 0 },
                if is_completed { minutes } else { 0 },
                if is_interrupted { 1 } else { 0 },
            ],
        )?;

        Ok(())
    }

    fn parse_type(s: &str) -> PomodoroType {
        match s {
            "sport" => PomodoroType::Sport,
            "meditation" => PomodoroType::Meditation,
            "other" => PomodoroType::Other,
            _ => PomodoroType::Study,
        }
    }

    fn parse_record_status(s: &str) -> RecordStatus {
        match s {
            "interrupted" => RecordStatus::Interrupted,
            "cancelled" => RecordStatus::Cancelled,
            _ => RecordStatus::Completed,
        }
    }

    fn parse_datetime(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s)
            .unwrap_or_else(|_| DateTime::parse_from_rfc3339("1970-01-01T00:00:00Z").unwrap())
            .with_timezone(&Utc)
    }
}