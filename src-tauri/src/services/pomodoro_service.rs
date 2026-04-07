// src/services/pomodoro_service.rs
use std::sync::{Arc, Mutex, RwLock};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use dirs::data_dir;
use once_cell::sync::OnceCell;
use chrono::{Duration, Local, Utc};
use crate::db::get_db;
use crate::models::pomodoro::*;
use crate::db::pomodoro::PomodoroDb;
use crate::services::notification::NotificationService;

// 全局运行时状态管理
static RUNTIME_STATE: OnceCell<Arc<RwLock<PomodoroRuntimeState>>> = OnceCell::new();

/// 运行时状态（内存中）
pub struct PomodoroRuntimeState {
    /// 当前运行的计时器 config_id -> TimerState
    pub active_timers: HashMap<i64, PomodoroTimerState>,
    /// 配置缓存 config_id -> Config
    pub config_cache: HashMap<i64, PomodoroConfig>,
    /// 今日已完成专注次数统计（新增）
    pub today_focus_count: HashMap<i64, i32>,  // config_id -> count
}

impl PomodoroRuntimeState {
    pub fn new() -> Self {
        Self {
            active_timers: HashMap::new(),
            config_cache: HashMap::new(),
            today_focus_count: HashMap::new(),
        }
    }
}

/// 初始化全局运行时状态
pub fn init_runtime_state() {
    let _ = RUNTIME_STATE.set(Arc::new(RwLock::new(PomodoroRuntimeState::new())));
}

fn get_runtime() -> Option<Arc<RwLock<PomodoroRuntimeState>>> {
    RUNTIME_STATE.get().cloned()
}

pub struct PomodoroService;

impl PomodoroService {
    // ==================== 配置管理 ====================

    pub fn get_plan_pomodoros(plan_id: i64) -> Result<Vec<PomodoroConfig>, String> {
        PomodoroDb::get_configs_by_plan(plan_id)
            .map_err(|e| format!("查询失败: {}", e))
    }

    pub fn create_config(req: CreatePomodoroConfig) -> Result<i64, String> {
        PomodoroDb::create_config(&req)
            .map_err(|e| format!("创建失败: {}", e))
    }

    pub fn update_config(id: i64, req: UpdatePomodoroConfig) -> Result<usize, String> {
        PomodoroDb::update_config(id, &req)
            .map_err(|e| format!("更新失败: {}", e))
    }

    pub fn delete_config(id: i64) -> Result<usize, String> {
        let _ = Self::stop_timer(id);
        PomodoroDb::delete_config(id)
            .map_err(|e| format!("删除失败: {}", e))
    }

    pub fn get_config(id: i64) -> Result<PomodoroConfig, String> {
        // 先查缓存
        if let Some(rt) = get_runtime() {
            if let Ok(state) = rt.read() {
                if let Some(config) = state.config_cache.get(&id) {
                    return Ok(config.clone());
                }
            }
        }

        // 查数据库
        let config = PomodoroDb::get_config_by_id(id)
            .map_err(|e| format!("查询失败: {}", e))?
            .ok_or_else(|| "配置不存在".to_string())?;

        // 存入缓存
        if let Some(rt) = get_runtime() {
            if let Ok(mut state) = rt.write() {
                state.config_cache.insert(id, config.clone());
            }
        }

        Ok(config)
    }

    // ==================== 计时器控制 ====================

    pub fn start_timer(config_id: i64, force_new: bool) -> Result<PomodoroTimerState, String> {
        // 如果强制全新开始，删除旧状态
        if force_new {
            Self::remove_timer_state_file(config_id);
            if let Some(rt) = get_runtime() {
                if let Ok(mut runtime) = rt.write() {
                    runtime.active_timers.remove(&config_id);
                }
            }
        }

        // 尝试从文件恢复
        if !force_new {
            if let Some(saved_state) = Self::load_timer_state_from_file(config_id) {
                // 检查是否已过期
                if saved_state.remaining_seconds <= 0 {
                    println!("[Service] 计时器已过期，删除旧状态: config_id={}", config_id);
                    Self::remove_timer_state_file(config_id);
                } else {
                    println!("[Service] 从文件恢复计时器: config_id={}, phase={:?}, remaining={}s",
                             config_id, saved_state.phase, saved_state.remaining_seconds);

                    // 恢复到内存
                    if let Some(rt) = get_runtime() {
                        if let Ok(mut runtime) = rt.write() {
                            let mut state = saved_state.clone();
                            if state.status == PomodoroStatus::Running {
                                state.started_at = Some(Utc::now());
                            }
                            runtime.active_timers.insert(config_id, state.clone());
                            runtime.config_cache.insert(config_id, Self::get_config(config_id)?);
                            return Ok(state);
                        }
                    }
                }
            }
        }

        // 检查内存中是否已有运行中的计时器
        if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                if let Some(existing) = runtime.active_timers.get(&config_id) {
                    if existing.status == PomodoroStatus::Running {
                        return Err("该番茄钟已在运行中".to_string());
                    }
                    // 如果是暂停状态且不是强制新开始，恢复它
                    if existing.status == PomodoroStatus::Paused && !force_new {
                        drop(runtime);
                        return Self::resume_timer(config_id);
                    }
                }
            }
        }

        // 全新开始专注阶段
        let config = Self::get_config(config_id)?;

        // 获取今日已完成次数
        let completed_count = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                *runtime.today_focus_count.get(&config_id).unwrap_or(&0)
            } else { 0 }
        } else { 0 };

        let focus_seconds = config.duration * 60;
        // 从配置读取休息时长，默认5分钟
        let short_break_seconds = config.break_duration * 60;
        // 长休息默认15分钟
        let long_break_seconds = 15 * 60;
        // 默认4个专注后长休息
        let focus_count_before_long_break = 4;

        let state = PomodoroTimerState {
            config_id,
            status: PomodoroStatus::Running,
            phase: PomodoroPhase::Focus,  // 默认专注阶段
            remaining_seconds: focus_seconds,
            total_seconds: focus_seconds,
            started_at: Some(Utc::now()),
            paused_at: None,
            completed_focus_count: completed_count,  // 今日已完成专注次数
            total_focus_count: 0,  // 可由前端传入
            short_break_duration: short_break_seconds,
            long_break_duration: long_break_seconds,
            focus_count_before_long_break,
            current_phase_duration: focus_seconds,
        };

        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.insert(config_id, state.clone());
            }
        }

        // 保存到文件
        let _ = Self::save_timer_state_to_file(&state);

        println!("[Service] 全新启动专注计时器: config_id={}, duration={}s, phase=Focus",
                 config_id, state.total_seconds);

        // 发送通知
        let _ = NotificationService::notify(
            "🍅 专注开始",
            &format!("「{}」专注计时已开始", config.name)
        );

        Ok(state)
    }

    /// 开始休息阶段（新增）
    pub fn start_break(config_id: i64, break_type: BreakType, duration_seconds: i32) -> Result<PomodoroTimerState, String> {
        // 获取当前状态
        let mut state = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                runtime.active_timers.get(&config_id).cloned()
            } else { None }
        } else { None }.ok_or_else(|| "未找到运行中的番茄钟".to_string())?;

        // 验证当前阶段是专注且已完成
        if state.phase != PomodoroPhase::Focus && state.phase != PomodoroPhase::Idle {
            return Err("当前不是专注阶段，无法开始休息".to_string());
        }

        // 更新为休息阶段
        state.phase = match break_type {
            BreakType::Short => PomodoroPhase::ShortBreak,
            BreakType::Long => PomodoroPhase::LongBreak,
        };
        state.status = PomodoroStatus::Running;
        state.remaining_seconds = duration_seconds;
        state.total_seconds = duration_seconds;
        state.current_phase_duration = duration_seconds;
        state.started_at = Some(Utc::now());
        state.paused_at = None;

        // 保存到内存
        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.insert(config_id, state.clone());
            }
        }

        // 保存到文件
        let _ = Self::save_timer_state_to_file(&state);

        println!("[Service] 开始休息: config_id={:?}, type={:?}, duration={}s",
                 config_id, break_type, duration_seconds);

        // 发送通知
        let break_name = match break_type {
            BreakType::Short => "短休息",
            BreakType::Long => "长休息",
        };
        let _ = NotificationService::notify(
            &format!("☕ {}", break_name),
            &format!("{}分钟休息开始，放松一下", duration_seconds / 60)
        );

        Ok(state)
    }

    /// 完成休息，准备下一次专注（新增）
    pub fn complete_break(config_id: i64) -> Result<PomodoroTimerState, String> {
        let mut state = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                runtime.active_timers.get(&config_id).cloned()
            } else { None }
        } else { None }.ok_or_else(|| "未找到休息中的番茄钟".to_string())?;

        // 验证当前是休息阶段
        if state.phase != PomodoroPhase::ShortBreak && state.phase != PomodoroPhase::LongBreak {
            return Err("当前不是休息阶段".to_string());
        }

        // 增加已完成专注计数
        state.completed_focus_count += 1;

        // 重置为专注准备状态
        state.phase = PomodoroPhase::Idle;
        state.status = PomodoroStatus::Idle;
        state.remaining_seconds = 0;

        // 更新今日计数
        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.today_focus_count.insert(config_id, state.completed_focus_count);
            }
        }

        // 删除状态文件（休息完成，准备新的开始）
        Self::remove_timer_state_file(config_id);

        println!("[Service] 休息完成: config_id={}, completed_count={}",
                 config_id, state.completed_focus_count);

        // 发送通知
        let _ = NotificationService::notify(
            "✅ 休息结束",
            "准备好开始新的专注了吗？"
        );

        Ok(state)
    }

    /// 跳过休息（新增）
    pub fn skip_break(config_id: i64) -> Result<PomodoroTimerState, String> {
        let mut state = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                runtime.active_timers.get(&config_id).cloned()
            } else { None }
        } else { None }.ok_or_else(|| "未找到休息中的番茄钟".to_string())?;

        // 验证当前是休息阶段
        if state.phase != PomodoroPhase::ShortBreak && state.phase != PomodoroPhase::LongBreak {
            return Err("当前不是休息阶段".to_string());
        }

        // 不增加专注计数，直接重置为空闲状态
        state.phase = PomodoroPhase::Idle;
        state.status = PomodoroStatus::Idle;
        state.remaining_seconds = 0;

        // 删除状态文件
        Self::remove_timer_state_file(config_id);

        println!("[Service] 跳过休息: config_id={}", config_id);

        Ok(state)
    }

    /// 暂停计时器
    pub fn pause_timer(config_id: i64) -> Result<PomodoroTimerState, String> {
        // 如果内存中没有，尝试从文件加载
        let need_restore = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                !runtime.active_timers.contains_key(&config_id)
            } else { true }
        } else { true };

        if need_restore {
            if let Some(saved_state) = Self::load_timer_state_from_file(config_id) {
                if let Some(rt) = get_runtime() {
                    if let Ok(mut runtime) = rt.write() {
                        runtime.active_timers.insert(config_id, saved_state);
                    }
                }
            }
        }

        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                if let Some(state) = runtime.active_timers.get_mut(&config_id) {
                    if state.status != PomodoroStatus::Running {
                        return Err("番茄钟未在运行".to_string());
                    }

                    // 计算实际经过的时间，更新剩余时间
                    if let Some(started) = state.started_at {
                        let elapsed = (Utc::now() - started).num_seconds();
                        state.remaining_seconds = (state.remaining_seconds - elapsed as i32).max(0);
                    }

                    state.status = PomodoroStatus::Paused;
                    state.paused_at = Some(Utc::now());

                    // 保存到文件
                    let _ = Self::save_timer_state_to_file(&state);

                    return Ok(state.clone());
                }
            }
        }
        Err("未找到运行中的番茄钟".to_string())
    }

    /// 恢复计时器
    pub fn resume_timer(config_id: i64) -> Result<PomodoroTimerState, String> {
        // 同样支持从文件恢复
        let need_restore = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                !runtime.active_timers.contains_key(&config_id)
            } else { true }
        } else { true };

        if need_restore {
            if let Some(saved_state) = Self::load_timer_state_from_file(config_id) {
                if let Some(rt) = get_runtime() {
                    if let Ok(mut runtime) = rt.write() {
                        runtime.active_timers.insert(config_id, saved_state);
                    }
                }
            }
        }

        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                if let Some(state) = runtime.active_timers.get_mut(&config_id) {
                    if state.status != PomodoroStatus::Paused {
                        return Err("番茄钟未在暂停状态".to_string());
                    }
                    state.status = PomodoroStatus::Running;
                    state.started_at = Some(Utc::now());
                    state.paused_at = None;

                    // 保存到文件
                    let _ = Self::save_timer_state_to_file(&state);

                    return Ok(state.clone());
                }
            }
        }
        Err("未找到暂停的番茄钟".to_string())
    }

    /// 停止计时器（暂停并保存状态）
    pub fn stop_timer(config_id: i64) -> Result<PomodoroTimerState, String> {
        let need_restore = if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                !runtime.active_timers.contains_key(&config_id)
            } else { true }
        } else { true };

        if need_restore {
            if let Some(saved_state) = Self::load_timer_state_from_file(config_id) {
                if let Some(rt) = get_runtime() {
                    if let Ok(mut runtime) = rt.write() {
                        runtime.active_timers.insert(config_id, saved_state);
                    }
                }
            }
        }

        let mut state = if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.get(&config_id).cloned()
            } else { None }
        } else { None };

        let mut state = state.ok_or_else(|| "未找到运行中的番茄钟".to_string())?;

        // 计算实际进行的秒数
        if state.status == PomodoroStatus::Running {
            if let Some(started) = state.started_at {
                let elapsed = (Utc::now() - started).num_seconds();
                state.remaining_seconds = (state.remaining_seconds - elapsed as i32).max(0);
            }
        }

        state.status = PomodoroStatus::Paused;
        state.paused_at = Some(Utc::now());

        // 更新内存和文件
        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.insert(config_id, state.clone());
            }
        }
        let _ = Self::save_timer_state_to_file(&state);

        println!("[Service] 番茄钟暂停: config_id={}, remaining={}s, phase={:?}",
                 config_id, state.remaining_seconds, state.phase);

        Ok(state)
    }

    /// 获取计时器状态（修改：支持阶段信息）
    pub fn get_timer_state(config_id: i64) -> Option<PomodoroTimerState> {
        // 先查内存
        if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                if let Some(state) = runtime.active_timers.get(&config_id) {
                    // 如果是运行中，计算实时剩余时间
                    let mut state = state.clone();
                    if state.status == PomodoroStatus::Running {
                        if let Some(started) = state.started_at {
                            let elapsed = (Utc::now() - started).num_seconds();
                            state.remaining_seconds = (state.remaining_seconds - elapsed as i32).max(0);

                            // 检查是否阶段完成
                            if state.remaining_seconds <= 0 {
                                state.status = PomodoroStatus::Completed;
                            }
                        }
                    }
                    return Some(state);
                }
            }
        }

        // 内存没有，查文件
        Self::load_timer_state_from_file(config_id)
    }

    /// 获取所有活跃计时器
    pub fn get_all_active_timers() -> Vec<PomodoroTimerState> {
        if let Some(rt) = get_runtime() {
            if let Ok(runtime) = rt.read() {
                return runtime.active_timers.values().cloned().collect();
            }
        }
        vec![]
    }

    // ==================== 统计查询 ====================

    /// 获取计划统计
    pub fn get_plan_stats(plan_id: i64) -> Result<PlanPomodoroStats, String> {
        PomodoroDb::get_plan_stats(plan_id)
            .map_err(|e| format!("查询计划统计失败: {}", e))
    }

    /// 获取今日记录
    pub fn get_today_records(plan_id: Option<i64>) -> Result<Vec<PomodoroRecord>, String> {
        PomodoroDb::get_today_records(plan_id)
            .map_err(|e| format!("查询记录失败: {}", e))
    }

    /// 完成专注阶段（修改：支持阶段完成）
    pub fn complete_timer(config_id: i64, actual_duration: i32) -> Result<PomodoroRecord, String> {
        // 只获取一次状态
        let state = if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.remove(&config_id)
            } else {
                return Err("状态锁获取失败".to_string());
            }
        } else {
            return Err("运行时未初始化".to_string());
        };

        // 如果内存没有，从文件加载
        let state = match state {
            Some(s) => s,
            None => {
                println!("[Service] 内存中未找到，尝试从文件加载: config_id={}", config_id);
                Self::load_timer_state_from_file(config_id)
                    .ok_or_else(|| "未找到运行中的番茄钟".to_string())?
            }
        };

        // 验证当前是专注阶段
        if state.phase != PomodoroPhase::Focus {
            return Err("当前不是专注阶段，无法完成专注记录".to_string());
        }

        // 计算实际经过的时长
        let mut expected_duration = if state.remaining_seconds <= 0 {
            state.total_seconds
        } else {
            state.total_seconds - state.remaining_seconds
        };

        let config = Self::get_config(config_id)?;

        // 校验（允许±10秒误差）
        if (actual_duration - expected_duration).abs() > 10 {
            println!("[Warn] 时长校验不通过: expected={}, actual={}, 使用后端计算值",
                     expected_duration, actual_duration);
            expected_duration = config.duration * 60;
        }


        let record = PomodoroRecord {
            id: 0,
            config_id,
            plan_id: Some(config.plan_id),
            duration: expected_duration,
            target_duration: state.total_seconds,
            status: RecordStatus::Completed,
            started_at: state.started_at.unwrap_or_else(Utc::now),
            ended_at: Some(Utc::now()),
            note: None,
            phase: Some("focus".to_string()),  // 标记为专注阶段
        };

        // 保存到数据库
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        PomodoroDb::create_record(&conn, &record)
            .map_err(|e| format!("保存记录失败: {}", e))?;

        // 更新今日计数
        if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                let count = runtime.today_focus_count.entry(config_id).or_insert(0);
                *count += 1;
            }
        }

        // 删除状态文件（专注阶段完成，准备休息）
        Self::remove_timer_state_file(config_id);

        println!("[Success] 专注完成: config_id={}, duration={}s, count={}",
                 config_id, record.duration, state.completed_focus_count + 1);

        let _ = NotificationService::notify(
            "🍅 专注完成",
            &format!("「{}」专注完成！休息一下吧", config.name)
        );

        Ok(record)
    }

    /// 中断番茄钟（修改：支持阶段标记）
    pub fn interrupt_timer(config_id: i64) -> Result<PomodoroRecord, String> {
        // 获取状态（从内存或文件）
        let mut state = if let Some(rt) = get_runtime() {
            if let Ok(mut runtime) = rt.write() {
                runtime.active_timers.remove(&config_id)
            } else { None }
        } else { None };

        // 如果内存没有，从文件加载
        if state.is_none() {
            state = Self::load_timer_state_from_file(config_id);
        }

        let state = state.ok_or_else(|| "未找到运行中的番茄钟".to_string())?;

        // 计算实际进行的秒数
        let mut actual_seconds = state.total_seconds - state.remaining_seconds;

        // 如果正在运行，计算当前这段的时间
        if state.status == PomodoroStatus::Running {
            if let Some(started) = state.started_at {
                let elapsed = (Utc::now() - started).num_seconds();
                actual_seconds += elapsed as i32;
            }
        }

        // 如果时间太短，不创建记录
        if actual_seconds < 5 {
            println!("[Service] 专注时间太短，不创建记录: {}s", actual_seconds);
            Self::remove_timer_state_file(config_id);
            return Err("专注时间太短".to_string());
        }

        let config = Self::get_config(config_id)?;

        let phase_str = match state.phase {
            PomodoroPhase::Focus => "focus",
            PomodoroPhase::ShortBreak => "short_break",
            PomodoroPhase::LongBreak => "long_break",
            _ => "unknown",
        };

        let record = PomodoroRecord {
            id: 0,
            config_id,
            plan_id: Some(config.plan_id),
            duration: actual_seconds,
            target_duration: state.total_seconds,
            status: RecordStatus::Interrupted,
            started_at: state.started_at.unwrap_or_else(Utc::now),
            ended_at: Some(Utc::now()),
            note: None,
            phase: Some(phase_str.to_string()),
        };

        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        PomodoroDb::create_record(&conn, &record)
            .map_err(|e| format!("保存记录失败: {}", e))?;

        // 删除状态文件
        Self::remove_timer_state_file(config_id);

        let _ = NotificationService::notify(
            "⏹️ 番茄钟中断",
            &format!("「{}」已中断，下次继续加油", config.name)
        );

        Ok(record)
    }

    pub fn get_today_overview() -> Result<TodayOverview, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        PomodoroDb::get_today_overview(&conn)
            .map_err(|e| format!("查询概览失败: {}", e))
    }

    pub fn get_daily_stats(plan_id: i64, days: i32) -> Result<Vec<DailyStat>, String> {
        let db = get_db().map_err(|e| format!("数据库获取失败: {:?}", e))?;
        let conn = db.lock().map_err(|e| format!("数据库锁失败: {:?}", e))?;

        let end_date = Local::now().format("%Y-%m-%d").to_string();
        let start_date = (Local::now() - Duration::days(days as i64))
            .format("%Y-%m-%d").to_string();

        PomodoroDb::get_daily_stats(&conn, plan_id, &start_date, &end_date)
            .map_err(|e| format!("查询统计失败: {}", e))
    }

    /// 获取状态文件路径
    fn get_state_file_path(config_id: i64) -> PathBuf {
        let app_dir = data_dir().unwrap_or_else(|| PathBuf::from("."));
        let pomodoro_dir = app_dir.join("pomodoro_states");
        fs::create_dir_all(&pomodoro_dir).ok();
        pomodoro_dir.join(format!("timer_{}.json", config_id))
    }

    /// 保存计时器状态到文件
    fn save_timer_state_to_file(state: &PomodoroTimerState) -> Result<(), String> {
        let path = Self::get_state_file_path(state.config_id);
        let json = serde_json::to_string(state)
            .map_err(|e| format!("序列化失败: {}", e))?;
        fs::write(&path, json)
            .map_err(|e| format!("写入状态文件失败: {}", e))?;
        Ok(())
    }

    /// 从文件加载计时器状态
    fn load_timer_state_from_file(config_id: i64) -> Option<PomodoroTimerState> {
        let path = Self::get_state_file_path(config_id);
        if let Ok(json) = fs::read_to_string(&path) {
            if let Ok(mut state) = serde_json::from_str::<PomodoroTimerState>(&json) {
                // 计算从暂停到现在经过的时间，调整剩余时间
                if state.status == PomodoroStatus::Running && state.started_at.is_some() {
                    let now = Utc::now();
                    let elapsed = (now - state.started_at.unwrap()).num_seconds();
                    state.remaining_seconds = (state.remaining_seconds - elapsed as i32).max(0);
                    if state.remaining_seconds <= 0 {
                        // 已经完成，删除文件
                        fs::remove_file(&path).ok();
                        return None;
                    }
                }
                return Some(state);
            }
        }
        None
    }

    /// 删除计时器状态文件
    fn remove_timer_state_file(config_id: i64) {
        let path = Self::get_state_file_path(config_id);
        fs::remove_file(&path).ok();
    }
}