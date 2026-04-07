// src/db/memory.rs

use rusqlite::{params, Connection};
use chrono::{DateTime, NaiveDateTime, Utc};
use crate::models::memory::*;


pub struct MemoryDb;

impl MemoryDb {
    pub fn create_highlight(
        conn: &Connection,
        node_id: i64,
        text: &str,
        color: &str,
        context_before: Option<&str>,
        context_after: Option<&str>,
        start_pos: Option<i32>,
        end_pos: Option<i32>,
    ) -> rusqlite::Result<Highlight> {
        let created_at = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO highlights (node_id, text, color, context_before, context_after, start_pos, end_pos, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
            node_id,
            text,
            color,
            context_before,
            context_after,
            start_pos,
            end_pos,
            created_at,
        ],
        )?;

        let id = conn.last_insert_rowid();

        Ok(Highlight {
            id,
            node_id,
            text: text.to_string(),
            color: color.to_string().into(),
            context_before: context_before.map(|s| s.to_string()),
            context_after: context_after.map(|s| s.to_string()),
            start_pos,
            end_pos,
            created_at: Self::parse_datetime(&created_at),
        })
    }

    /// 获取笔记的所有高亮
    pub fn get_highlights_by_node(conn: &Connection, node_id: i64) -> rusqlite::Result<Vec<Highlight>> {
        let mut stmt = conn.prepare(
            "SELECT id, node_id, text, color, context_before, context_after,
                start_pos, end_pos, created_at
         FROM highlights WHERE node_id = ?1
         ORDER BY created_at DESC"
        )?;

        let highlights = stmt.query_map(params![node_id], |row| {
            Ok(Highlight {
                id: row.get(0)?,
                node_id: row.get(1)?,
                text: row.get(2)?,
                color: row.get::<_, String>(3)?.into(),
                context_before: row.get(4)?,
                context_after: row.get(5)?,
                start_pos: row.get(6)?,
                end_pos: row.get(7)?,
                created_at: Self::parse_datetime(&row.get::<_, String>(8)?),
            })
        })?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(highlights)
    }

    /// 删除高亮
    pub fn delete_highlight(conn: &Connection, highlight_id: i64) -> rusqlite::Result<()> {
        conn.execute(
            "DELETE FROM memory_units WHERE highlight_id = ?1",
            params![highlight_id],
        )?;

        conn.execute(
            "DELETE FROM highlights WHERE id = ?1",
            params![highlight_id],
        )?;

        Ok(())
    }

    /// 批量删除高亮
    pub fn batch_delete_highlights(conn: &Connection, highlight_ids: &[i64]) -> rusqlite::Result<()> {
        if highlight_ids.is_empty() {
            return Ok(());
        }

        let placeholders: Vec<String> = highlight_ids.iter().map(|_| "?".to_string()).collect();
        let params: Vec<&dyn rusqlite::ToSql> = highlight_ids.iter()
            .map(|id| id as &dyn rusqlite::ToSql)
            .collect();

        let sql = format!(
            "DELETE FROM memory_units WHERE highlight_id IN ({})",
            placeholders.join(",")
        );
        conn.execute(&sql, params.as_slice())?;

        let sql = format!(
            "DELETE FROM highlights WHERE id IN ({})",
            placeholders.join(",")
        );
        conn.execute(&sql, params.as_slice())?;

        Ok(())
    }
    // ==================== 辅助函数 ====================

    fn parse_datetime(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s)
            .or_else(|_| DateTime::parse_from_rfc3339(&format!("{}Z", s)))
            .unwrap_or_else(|_| {
                DateTime::from(NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                    .map(|dt| DateTime::from_naive_utc_and_offset(dt, chrono::Utc))
                    .unwrap_or_else(|_| Utc::now()))
            })
            .with_timezone(&Utc)
    }

    // ==================== 记忆单元管理 ====================

    /// 从高亮创建记忆单元
    pub fn create_from_highlight(
        conn: &Connection,
        highlight_id: i64,
        node_id: i64,
        plan_id: Option<i64>,
    ) -> rusqlite::Result<i64> {
        // 获取高亮信息
        let highlight: Highlight = conn.query_row(
            "SELECT id, node_id, text, color, context_before, context_after,
                    start_pos, end_pos, created_at
             FROM highlights WHERE id = ?1",
            params![highlight_id],
            |row| {
                Ok(Highlight {
                    id: row.get(0)?,
                    node_id: row.get(1)?,
                    text: row.get(2)?,
                    color: row.get::<_, String>(3)?.into(),
                    context_before: row.get(4)?,
                    context_after: row.get(5)?,
                    start_pos: row.get(6)?,
                    end_pos: row.get(7)?,
                    created_at: Self::parse_datetime(&row.get::<_, String>(8)?),
                })
            }
        )?;

        // 生成问题和答案（挖空格式）
        let question = format!(
            "{}[...]{}",
            highlight.context_before.as_deref().unwrap_or(""),
            highlight.context_after.as_deref().unwrap_or("")
        );
        let answer = highlight.text.clone();
        let full_context = format!(
            "{} {} {}",
            highlight.context_before.as_deref().unwrap_or(""),
            highlight.text,
            highlight.context_after.as_deref().unwrap_or("")
        );

        // 根据颜色获取SRS初始参数
        let (interval, ease) = highlight.color.to_srs_params();
        let next_review = Utc::now() + chrono::Duration::days(interval as i64);

        conn.execute(
            "INSERT INTO memory_units
             (highlight_id, node_id, plan_id, question, answer, full_context,
              source_color, interval_days, ease_factor, next_review_at, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
            params![
                highlight_id,
                node_id,
                plan_id,
                question,
                answer,
                full_context,
                highlight.color.as_str(),
                interval,
                ease,
                next_review.to_rfc3339(),
                "new",
                Utc::now().to_rfc3339(),
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    /// 批量创建记忆单元
    pub fn batch_create_from_highlights(
        conn: &Connection,
        node_id: i64,
        highlight_ids: &[i64],
        plan_id: Option<i64>,
    ) -> rusqlite::Result<Vec<i64>> {
        let mut unit_ids = Vec::new();
        for highlight_id in highlight_ids {
            match Self::create_from_highlight(conn, *highlight_id, node_id, plan_id) {
                Ok(id) => unit_ids.push(id),
                Err(e) => eprintln!("[MemoryDb] 创建单元失败 highlight_id={}: {}", highlight_id, e),
            }
        }
        Ok(unit_ids)
    }

    /// 获取待复习单元
    pub fn get_due_units(
        conn: &Connection,
        plan_id: Option<i64>,
        node_id: Option<i64>,
        limit: i32,
    ) -> rusqlite::Result<Vec<MemoryUnit>> {
        let now = Utc::now().to_rfc3339();

        let (sql, params_vec): (&str, Vec<Box<dyn rusqlite::ToSql>>) = match (plan_id, node_id) {
            (Some(pid), _) => (
                "SELECT id, highlight_id, node_id, plan_id, question, answer, full_context,
                        source_color, ai_generated, ai_variant_of,
                        interval_days, repetition_count, ease_factor, next_review_at, last_review_at,
                        status, total_reviews, correct_streak, max_streak, avg_response_ms,
                        created_at, updated_at
                 FROM memory_units
                 WHERE plan_id = ?1 AND next_review_at <= ?2 AND status != 'mastered'
                 ORDER BY
                    CASE status
                        WHEN 'lapsed' THEN 0
                        WHEN 'new' THEN 1
                        WHEN 'learning' THEN 2
                        ELSE 3
                    END,
                    next_review_at ASC
                 LIMIT ?3",
                vec![Box::new(pid), Box::new(now.clone()), Box::new(limit)]
            ),
            (None, Some(nid)) => (
                "SELECT id, highlight_id, node_id, plan_id, question, answer, full_context,
                        source_color, ai_generated, ai_variant_of,
                        interval_days, repetition_count, ease_factor, next_review_at, last_review_at,
                        status, total_reviews, correct_streak, max_streak, avg_response_ms,
                        created_at, updated_at
                 FROM memory_units
                 WHERE node_id = ?1 AND next_review_at <= ?2 AND status != 'mastered'
                 ORDER BY
                    CASE status
                        WHEN 'lapsed' THEN 0
                        WHEN 'new' THEN 1
                        WHEN 'learning' THEN 2
                        ELSE 3
                    END,
                    next_review_at ASC
                 LIMIT ?3",
                vec![Box::new(nid), Box::new(now.clone()), Box::new(limit)]
            ),
            (None, None) => (
                "SELECT id, highlight_id, node_id, plan_id, question, answer, full_context,
                        source_color, ai_generated, ai_variant_of,
                        interval_days, repetition_count, ease_factor, next_review_at, last_review_at,
                        status, total_reviews, correct_streak, max_streak, avg_response_ms,
                        created_at, updated_at
                 FROM memory_units
                 WHERE next_review_at <= ?1 AND status != 'mastered'
                 ORDER BY
                    CASE status
                        WHEN 'lapsed' THEN 0
                        WHEN 'new' THEN 1
                        WHEN 'learning' THEN 2
                        ELSE 3
                    END,
                    next_review_at ASC
                 LIMIT ?2",
                vec![Box::new(now.clone()), Box::new(limit)]
            ),
        };

        let mut stmt = conn.prepare(sql)?;
        let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();

        let units = stmt.query_map(&*param_refs, |row| {
            Ok(MemoryUnit {
                id: row.get(0)?,
                highlight_id: row.get(1)?,
                node_id: row.get(2)?,
                plan_id: row.get(3)?,
                question: row.get(4)?,
                answer: row.get(5)?,
                full_context: row.get(6)?,
                source_color: row.get::<_, String>(7)?.into(),
                ai_generated: row.get(8)?,
                ai_variant_of: row.get(9)?,
                srs: SrsData {
                    interval_days: row.get(10)?,
                    repetition_count: row.get(11)?,
                    ease_factor: row.get(12)?,
                    next_review: Self::parse_datetime(&row.get::<_, String>(13)?),
                    last_review: row.get::<_, Option<String>>(14)?.map(|s| Self::parse_datetime(&s)),
                },
                status: row.get::<_, String>(15)?.into(),
                stats: MemoryStats {
                    total_reviews: row.get(16)?,
                    correct_streak: row.get(17)?,
                    max_streak: row.get(18)?,
                    avg_response_ms: row.get(19)?,
                },
                created_at: Self::parse_datetime(&row.get::<_, String>(20)?),
                updated_at: Self::parse_datetime(&row.get::<_, String>(21)?),
            })
        })?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(units)
    }

    /// 获取单个单元
    pub fn get_unit_by_id(conn: &Connection, id: i64) -> rusqlite::Result<MemoryUnit> {
        let mut stmt = conn.prepare(
            "SELECT id, highlight_id, node_id, plan_id, question, answer, full_context,
                    source_color, ai_generated, ai_variant_of,
                    interval_days, repetition_count, ease_factor, next_review_at, last_review_at,
                    status, total_reviews, correct_streak, max_streak, avg_response_ms,
                    created_at, updated_at
             FROM memory_units WHERE id = ?1"
        )?;

        stmt.query_row(params![id], |row| {
            Ok(MemoryUnit {
                id: row.get(0)?,
                highlight_id: row.get(1)?,
                node_id: row.get(2)?,
                plan_id: row.get(3)?,
                question: row.get(4)?,
                answer: row.get(5)?,
                full_context: row.get(6)?,
                source_color: row.get::<_, String>(7)?.into(),
                ai_generated: row.get(8)?,
                ai_variant_of: row.get(9)?,
                srs: SrsData {
                    interval_days: row.get(10)?,
                    repetition_count: row.get(11)?,
                    ease_factor: row.get(12)?,
                    next_review: Self::parse_datetime(&row.get::<_, String>(13)?),
                    last_review: row.get::<_, Option<String>>(14)?.map(|s| Self::parse_datetime(&s)),
                },
                status: row.get::<_, String>(15)?.into(),
                stats: MemoryStats {
                    total_reviews: row.get(16)?,
                    correct_streak: row.get(17)?,
                    max_streak: row.get(18)?,
                    avg_response_ms: row.get(19)?,
                },
                created_at: Self::parse_datetime(&row.get::<_, String>(20)?),
                updated_at: Self::parse_datetime(&row.get::<_, String>(21)?),
            })
        })
    }

    /// 更新SRS参数
    pub fn update_srs(
        conn: &mut Connection,
        unit_id: i64,
        quality: i32,
        response_time_ms: Option<i32>,
    ) -> rusqlite::Result<MemoryUnit> {
        let tx = conn.transaction()?;

        let current = Self::get_unit_by_id(&tx, unit_id)?;

        // SM-2算法
        let (new_interval, new_ease, new_repetition, new_status) =
            Self::calculate_srs(&current.srs, quality, current.status);

        let new_streak = if quality >= 3 {
            current.stats.correct_streak + 1
        } else {
            0
        };

        let new_max_streak = current.stats.max_streak.max(new_streak);

        let new_avg_ms = match (current.stats.avg_response_ms, response_time_ms) {
            (Some(old), Some(new)) => Some((old + new) / 2),
            (None, Some(new)) => Some(new),
            (old, None) => old,
        };

        let now = Utc::now();
        let next_review = now + chrono::Duration::days(new_interval as i64);

        tx.execute(
            "UPDATE memory_units SET
                interval_days = ?1,
                ease_factor = ?2,
                repetition_count = ?3,
                next_review_at = ?4,
                last_review_at = ?5,
                status = ?6,
                total_reviews = total_reviews + 1,
                correct_streak = ?7,
                max_streak = ?8,
                avg_response_ms = ?9,
                updated_at = ?10
             WHERE id = ?11",
            params![
                new_interval,
                new_ease,
                new_repetition,
                next_review.to_rfc3339(),
                now.to_rfc3339(),
                new_status.as_str(),
                new_streak,
                new_max_streak,
                new_avg_ms,
                now.to_rfc3339(),
                unit_id,
            ],
        )?;

        tx.commit()?;
        Self::get_unit_by_id(conn, unit_id)
    }

    /// SM-2算法计算
    fn calculate_srs(
        srs: &SrsData,
        quality: i32,
        current_status: MemoryStatus,
    ) -> (i32, f32, i32, MemoryStatus) {
        let mut new_interval = srs.interval_days;
        let mut new_ease = srs.ease_factor;
        let mut new_repetition = srs.repetition_count;
        let mut new_status = current_status;

        if quality >= 3 {
            // 回答正确
            if srs.repetition_count == 0 {
                new_interval = 1;
            } else if srs.repetition_count == 1 {
                new_interval = 6;
            } else {
                new_interval = (srs.interval_days as f32 * srs.ease_factor).round() as i32;
            }

            new_repetition = srs.repetition_count + 1;
            new_ease = srs.ease_factor + (0.1 - (5 - quality) as f32 * (0.08 + (5 - quality) as f32 * 0.02));
            new_ease = new_ease.max(1.3);

            if new_repetition >= 2 && new_interval >= 21 {
                new_status = MemoryStatus::Mastered;
            } else {
                new_status = MemoryStatus::Review;
            }
        } else {
            // 回答错误
            new_interval = 1;
            new_repetition = 0;
            new_ease = (srs.ease_factor - 0.8).max(1.3);
            new_status = MemoryStatus::Lapsed;
        }

        (new_interval, new_ease, new_repetition, new_status)
    }

    /// 获取统计面板数据
    pub fn get_dashboard_stats(
        conn: &Connection,
        plan_id: Option<i64>,
    ) -> rusqlite::Result<MemoryDashboardStats> {
        let now = Utc::now();
        let today = now.format("%Y-%m-%d").to_string();
        let tomorrow = (now + chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        let week_later = (now + chrono::Duration::days(7)).format("%Y-%m-%d").to_string();

        let where_clause = plan_id.map(|_| "WHERE plan_id = ?1").unwrap_or("");
        let params: Vec<Box<dyn rusqlite::ToSql>> = if let Some(pid) = plan_id {
            vec![Box::new(pid)]
        } else {
            vec![]
        };

        // 总单元数
        let total: i32 = conn.query_row(
            &format!("SELECT COUNT(*) FROM memory_units {}", where_clause),
            &*params.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            |row| row.get(0),
        )?;

        // 各状态数量
        let mastered: i32 = conn.query_row(
            &format!("SELECT COUNT(*) FROM memory_units {} AND status = 'mastered'", where_clause),
            &*params.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            |row| row.get(0),
        ).unwrap_or(0);

        let learning: i32 = conn.query_row(
            &format!("SELECT COUNT(*) FROM memory_units {} AND status = 'learning'", where_clause),
            &*params.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            |row| row.get(0),
        ).unwrap_or(0);

        let new_count: i32 = conn.query_row(
            &format!("SELECT COUNT(*) FROM memory_units {} AND status = 'new'", where_clause),
            &*params.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            |row| row.get(0),
        ).unwrap_or(0);

        let lapsed: i32 = conn.query_row(
            &format!("SELECT COUNT(*) FROM memory_units {} AND status = 'lapsed'", where_clause),
            &*params.iter().map(|p| p.as_ref()).collect::<Vec<_>>(),
            |row| row.get(0),
        ).unwrap_or(0);

        // 今日待复习
        let due_today: i32 = conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM memory_units {} AND date(next_review_at) <= ?{}",
                where_clause,
                params.len() + 1
            ),
            rusqlite::params_from_iter(
                params.iter().map(|p| p.as_ref()).chain([&today as &dyn rusqlite::ToSql])
            ),
            |row| row.get(0),
        ).unwrap_or(0);

        // 明日待复习
        let due_tomorrow: i32 = conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM memory_units {} AND date(next_review_at) = ?{}",
                where_clause,
                params.len() + 1
            ),
            rusqlite::params_from_iter(
                params.iter().map(|p| p.as_ref()).chain([&tomorrow as &dyn rusqlite::ToSql])
            ),
            |row| row.get(0),
        ).unwrap_or(0);

        // 本周待复习
        let due_this_week: i32 = conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM memory_units {} AND date(next_review_at) <= ?{} AND date(next_review_at) > ?{}",
                where_clause,
                params.len() + 1,
                params.len() + 2
            ),
            rusqlite::params_from_iter(
                params.iter().map(|p| p.as_ref())
                    .chain([&week_later as &dyn rusqlite::ToSql])
                    .chain([&today as &dyn rusqlite::ToSql])
            ),
            |row| row.get(0),
        ).unwrap_or(0);

        // 今日复习次数
        let reviews_today: i32 = conn.query_row(
            "SELECT COUNT(*) FROM review_logs WHERE date(rated_at) = ?1",
            params![today],
            |row| row.get(0),
        ).unwrap_or(0);

        // 本周正确率
        let (correct_7d, total_7d): (i32, i32) = conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN quality_score >= 3 THEN 1 ELSE 0 END), 0),
                COUNT(*)
             FROM review_logs
             WHERE rated_at >= datetime('now', '-7 days')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap_or((0, 0));

        let correct_rate_7d = if total_7d > 0 {
            correct_7d as f32 / total_7d as f32
        } else {
            0.0
        };

        Ok(MemoryDashboardStats {
            total_units: total,
            mastered_units: mastered,
            learning_units: learning,
            new_units: new_count,
            lapsed_units: lapsed,
            due_today,
            due_tomorrow,
            due_this_week,
            mastery_rate: if total > 0 { mastered as f32 / total as f32 } else { 0.0 },
            reviews_today,
            reviews_this_week: total_7d,
            correct_rate_7d,
        })
    }

    // ==================== 计划-笔记关联 ====================

    pub fn link_note_to_plan(conn: &Connection, plan_id: i64, node_id: i64) -> rusqlite::Result<()> {
        conn.execute(
            "INSERT OR IGNORE INTO plan_note_links (plan_id, node_id) VALUES (?1, ?2)",
            params![plan_id, node_id],
        )?;
        Ok(())
    }

    pub fn get_linked_notes(conn: &Connection, plan_id: i64) -> rusqlite::Result<Vec<LinkedNoteSummary>> {
        let mut stmt = conn.prepare(
            "SELECT n.id, n.name,
                    COUNT(m.id) as total_units,
                    SUM(CASE WHEN date(m.next_review_at) <= date('now') THEN 1 ELSE 0 END) as due_units,
                    AVG(CASE WHEN m.status = 'mastered' THEN 1.0 ELSE 0.0 END) as mastered_rate
             FROM tree_nodes n
             JOIN plan_note_links l ON n.id = l.node_id
             LEFT JOIN memory_units m ON n.id = m.node_id
             WHERE l.plan_id = ?1
             GROUP BY n.id"
        )?;

        let notes = stmt.query_map(params![plan_id], |row| {
            Ok(LinkedNoteSummary {
                node_id: row.get(0)?,
                node_name: row.get(1)?,
                total_units: row.get::<_, i64>(2)? as i32,
                due_units: row.get::<_, i64>(3).unwrap_or(0) as i32,
                mastered_rate: row.get::<_, f64>(4).unwrap_or(0.0) as f32,
            })
        })?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(notes)
    }


    /// 获取笔记下所有高亮与记忆单元的映射关系
    pub fn get_highlight_unit_mappings(
        conn: &Connection,
        node_id: i64,
    ) -> Result<Vec<HighlightUnitMapping>, rusqlite::Error> {
        let mut stmt = conn.prepare(
            r#"
            SELECT
                h.id as highlight_id,
                u.id as unit_id
            FROM highlights h
            LEFT JOIN memory_units u ON u.highlight_id = h.id
            WHERE h.node_id = ?1
              AND u.id IS NOT NULL
            "#
        )?;

        let mappings = stmt.query_map([node_id], |row| {
            Ok(HighlightUnitMapping {
                highlight_id: row.get(0)?,
                unit_id: row.get(1)?,
            })
        })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(mappings)
    }

    /// 获取笔记下所有记忆单元详情
    pub fn get_memory_units_by_node(
        conn: &Connection,
        node_id: i64,
    ) -> Result<Vec<MemoryUnitSummary>, rusqlite::Error> {
        let mut stmt = conn.prepare(
            r#"
            SELECT
                u.id,
                u.highlight_id,
                u.node_id,
                u.question,
                u.answer,
                u.full_context,
                h.color as source_color,
                u.status,
                u.interval_days,
                u.repetition_count,
                u.ease_factor,
                u.next_review_at,
                u.last_review_at,
                u.total_reviews,
                u.correct_streak,
                u.max_streak,
                u.created_at,
                u.updated_at
            FROM memory_units u
            JOIN highlights h ON h.id = u.highlight_id
            WHERE u.node_id = ?1
            ORDER BY u.created_at DESC
            "#
        )?;

        let units = stmt.query_map([node_id], |row| {
            Ok(MemoryUnitSummary {
                id: row.get(0)?,
                highlight_id: row.get(1)?,
                node_id: row.get(2)?,
                question: row.get(3)?,
                answer: row.get(4)?,
                full_context: row.get(5)?,
                source_color: row.get(6)?,
                status: row.get(7)?,
                srs: SrsData {
                    interval_days: row.get(8)?,
                    repetition_count: row.get(9)?,
                    ease_factor: row.get(10)?,
                    next_review: row.get(11)?,
                    last_review: row.get(12)?,
                },
                stats: MemoryStats {
                    total_reviews: row.get(13)?,
                    correct_streak: row.get(14)?,
                    max_streak: row.get(15)?,
                    avg_response_ms: None,
                },
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
            })
        })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(units)
    }
}