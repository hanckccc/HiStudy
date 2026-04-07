// src/services/srs_engine.rs（新建文件）

use chrono::{DateTime, Duration, Utc};
use crate::models::memory::{SrsData, MemoryStatus};

/// SM-2 间隔重复算法实现
pub struct SRSEngine;

impl SRSEngine {
    /// 计算新的SRS参数
    ///
    /// # 参数
    /// - `current`: 当前SRS数据
    /// - `quality`: 用户评分 0-5（0-2=失败，3=困难但成功，4=成功，5=轻松成功）
    /// - `current_status`: 当前状态
    ///
    /// # 返回
    /// (新间隔天数, 新简易度, 新重复次数, 新状态)
    pub fn review(
        current: &SrsData,
        quality: i32,
        current_status: MemoryStatus,
    ) -> (i32, f32, i32, MemoryStatus) {
        assert!((0..=5).contains(&quality), "Quality must be 0-5");

        let old_ease = current.ease_factor;
        let old_interval = current.interval_days;
        let old_repetition = current.repetition_count;

        // 1. 计算新简易度（Ease Factor）
        // 公式：EF' = EF + (0.1 - (5-q) * (0.08 + (5-q) * 0.02))
        let new_ease = if quality >= 3 {
            let q = quality as f32;
            let adjustment = 0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02);
            (old_ease + adjustment).max(1.3).min(2.5)
        } else {
            // 失败时降低简易度
            (old_ease - 0.2).max(1.3)
        };

        // 2. 计算新间隔和重复次数
        let (new_interval, new_repetition, new_status) = if quality < 3 {
            // 失败：重置为1天，重复次数归零，状态变为lapsed
            (1, 0, MemoryStatus::Lapsed)
        } else {
            // 成功：根据重复次数计算间隔
            let interval = match old_repetition {
                0 => 1,  // 第一次成功：1天后复习
                1 => 6,  // 第二次成功：6天后复习
                _ => {
                    // 之后：间隔 = 旧间隔 * 简易度
                    let interval = (old_interval as f32 * new_ease).round() as i32;
                    interval.min(365) // 最大间隔1年
                }
            };

            // 状态更新
            let new_rep = old_repetition + 1;
            let status = if new_rep >= 2 {
                MemoryStatus::Review
            } else {
                MemoryStatus::Learning
            };

            (interval, new_rep, status)
        };

        (new_interval, new_ease, new_repetition, new_status)
    }

    /// 计算下次复习时间
    pub fn next_review_date(interval_days: i32) -> DateTime<Utc> {
        Utc::now() + Duration::days(interval_days as i64)
    }

    /// 估算掌握度（0.0 - 1.0）
    /// 基于：重复次数、连续正确次数、当前间隔
    pub fn estimate_mastery(srs: &SrsData, correct_streak: i32) -> f32 {
        let repetition_factor = (srs.repetition_count as f32 * 0.1).min(0.4);
        let streak_factor = (correct_streak as f32 * 0.05).min(0.3);
        let interval_factor = ((srs.interval_days as f32).ln() / 5.0).min(0.3);

        (repetition_factor + streak_factor + interval_factor).min(1.0)
    }
}