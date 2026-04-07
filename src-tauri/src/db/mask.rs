// src/db/mask.rs（新建文件）

use rusqlite::{params, Connection};
use crate::models::mask::*;
use chrono::Utc;

pub struct MaskDb;

impl MaskDb {
    /// 获取节点的所有遮罩
    pub fn get_masks_by_node(conn: &Connection, node_id: i64) -> rusqlite::Result<Vec<Mask>> {
        let mut stmt = conn.prepare(
            "SELECT id, node_id, x, y, width, height, color, text, revealed, created_at, updated_at
             FROM masks WHERE node_id = ?1 ORDER BY created_at ASC"
        )?;

        let masks = stmt.query_map(params![node_id], |row| {
            Ok(Mask {
                id: row.get(0)?,
                node_id: row.get(1)?,
                x: row.get(2)?,
                y: row.get(3)?,
                width: row.get(4)?,
                height: row.get(5)?,
                color: row.get::<_, String>(6)?.into(),
                text: row.get(7)?,
                revealed: row.get(8)?,
                created_at: Self::parse_datetime(&row.get::<_, String>(9)?),
                updated_at: Self::parse_datetime(&row.get::<_, String>(10)?),
            })
        })?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(masks)
    }

    /// 保存节点的遮罩列表（全量替换）
    pub fn save_masks(
        conn: &mut Connection,
        node_id: i64,
        masks: &[Mask]
    ) -> rusqlite::Result<()> {
        let tx =conn.transaction()?;

        // 1. 删除该节点的所有旧遮罩
        tx.execute("DELETE FROM masks WHERE node_id = ?1", params![node_id])?;

        // 2. 插入新遮罩
        for mask in masks {
            tx.execute(
                "INSERT INTO masks (id, node_id, x, y, width, height, color, text, revealed, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    mask.id,
                    mask.node_id,
                    mask.x,
                    mask.y,
                    mask.width,
                    mask.height,
                    mask.color.as_str(),
                    mask.text,
                    mask.revealed,
                    mask.created_at.to_rfc3339(),
                    mask.updated_at.to_rfc3339(),
                ],
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    /// 删除单个遮罩
    pub fn delete_mask(conn: &Connection, mask_id: &str) -> rusqlite::Result<usize> {
        conn.execute("DELETE FROM masks WHERE id = ?1", params![mask_id])
    }

    fn parse_datetime(s: &str) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339(s)
            .unwrap_or_else(|_| chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00Z").unwrap())
            .with_timezone(&chrono::Utc)
    }
}