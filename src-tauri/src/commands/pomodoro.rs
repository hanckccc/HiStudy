// src/commands/pomodoro.rs
use tauri::command;
use crate::models::pomodoro::*;
use crate::services::pomodoro_service::PomodoroService;

// ==================== 配置管理命令 ====================

#[command]
pub fn get_pomodoros_by_plan_cmd(plan_id: i64) -> ApiResponse<Vec<PomodoroConfig>> {
    println!("[Command] get_pomodoros_by_plan_cmd: plan_id={}", plan_id);
    match PomodoroService::get_plan_pomodoros(plan_id) {
        Ok(configs) => ApiResponse::success(configs),
        Err(e) => {
            eprintln!("[Error] 获取番茄钟列表失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

#[command]
pub fn create_pomodoro_cmd(request: CreatePomodoroConfig) -> ApiResponse<i64> {
    println!("[Command] create_pomodoro_cmd: plan_id={}, name={}", request.plan_id, request.name);
    match PomodoroService::create_config(request) {
        Ok(id) => {
            println!("[Success] 番茄钟创建成功: id={}", id);
            ApiResponse::success(id)
        }
        Err(e) => {
            eprintln!("[Error] 创建番茄钟失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

#[command]
pub fn update_pomodoro_cmd(id: i64, request: UpdatePomodoroConfig) -> ApiResponse<usize> {
    println!("[Command] update_pomodoro_cmd: id={}", id);
    match PomodoroService::update_config(id, request) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 更新番茄钟失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

#[command]
pub fn delete_pomodoro_cmd(id: i64) -> ApiResponse<usize> {
    println!("[Command] delete_pomodoro_cmd: id={}", id);
    match PomodoroService::delete_config(id) {
        Ok(rows) => ApiResponse::success(rows),
        Err(e) => {
            eprintln!("[Error] 删除番茄钟失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

// ==================== 计时器控制命令 ====================

#[command]
pub fn start_pomodoro_timer_cmd(
    config_id: i64,
    force_new: bool  // 默认 false，保持兼容
) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] start_pomodoro_timer_cmd: config_id={}, force_new={}", config_id, force_new);
    match PomodoroService::start_timer(config_id, force_new) {
        Ok(state) => {
            println!("[Success] 番茄钟启动: remaining={}s, phase={:?}, status={:?}",
                     state.remaining_seconds, state.phase, state.status);
            ApiResponse::success(state)
        }
        Err(e) => {
            eprintln!("[Error] 启动番茄钟失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

/// 开始休息阶段（新增）
#[command]
pub fn start_pomodoro_break_cmd(
    config_id: i64,
    break_type: String,  // "short" | "long"
    duration_seconds: i32
) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] start_pomodoro_break_cmd: config_id={}, type={}, duration={}s",
             config_id, break_type, duration_seconds);

    let break_type_enum = match break_type.as_str() {
        "short" => BreakType::Short,
        "long" => BreakType::Long,
        _ => return ApiResponse::error("无效的休息类型".to_string()),
    };

    match PomodoroService::start_break(config_id, break_type_enum, duration_seconds) {
        Ok(state) => {
            println!("[Success] 休息开始: phase={:?}, duration={}s", state.phase, state.remaining_seconds);
            ApiResponse::success(state)
        }
        Err(e) => {
            eprintln!("[Error] 开始休息失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

/// 完成休息，准备下一次专注（新增）
#[command]
pub fn complete_pomodoro_break_cmd(config_id: i64) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] complete_pomodoro_break_cmd: config_id={}", config_id);
    match PomodoroService::complete_break(config_id) {
        Ok(state) => {
            println!("[Success] 休息完成: completed_count={}", state.completed_focus_count);
            ApiResponse::success(state)
        }
        Err(e) => {
            eprintln!("[Error] 休息失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

/// 跳过休息（新增）
#[command]
pub fn skip_pomodoro_break_cmd(config_id: i64) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] skip_pomodoro_break_cmd: config_id={}", config_id);
    match PomodoroService::skip_break(config_id) {
        Ok(state) => {
            println!("[Success] 跳过休息: config_id={}", config_id);
            ApiResponse::success(state)
        }
        Err(e) => {
            eprintln!("[Error] 跳过休息失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

#[command]
pub fn pause_pomodoro_timer_cmd(config_id: i64) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] pause_pomodoro_timer_cmd: config_id={}", config_id);
    match PomodoroService::pause_timer(config_id) {
        Ok(state) => ApiResponse::success(state),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn resume_pomodoro_timer_cmd(config_id: i64) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] resume_pomodoro_timer_cmd: config_id={}", config_id);
    match PomodoroService::resume_timer(config_id) {
        Ok(state) => ApiResponse::success(state),
        Err(e) => ApiResponse::error(e),
    }
}

// 关键修复：stop_timer 现在返回 PomodoroTimerState 而不是 PomodoroRecord
// 这样前端可以正确处理暂停状态
#[command]
pub fn stop_pomodoro_timer_cmd(config_id: i64) -> ApiResponse<PomodoroTimerState> {
    println!("[Command] stop_pomodoro_timer_cmd: config_id={}", config_id);
    match PomodoroService::stop_timer(config_id) {
        Ok(state) => {
            println!("[Success] 番茄钟停止: remaining={}s, status={:?}, phase={:?}",
                     state.remaining_seconds, state.status, state.phase);
            ApiResponse::success(state)
        }
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_pomodoro_timer_state_cmd(config_id: i64) -> ApiResponse<Option<PomodoroTimerState>> {
    let state = PomodoroService::get_timer_state(config_id);
    ApiResponse::success(state)
}

// ==================== 统计查询命令 ====================

#[command]
pub fn get_pomodoro_stats_cmd(plan_id: i64) -> ApiResponse<PlanPomodoroStats> {
    match PomodoroService::get_plan_stats(plan_id) {
        Ok(stats) => ApiResponse::success(stats),
        Err(e) => ApiResponse::error(e),
    }
}

#[command]
pub fn get_today_pomodoro_records_cmd(plan_id: Option<i64>) -> ApiResponse<Vec<PomodoroRecord>> {
    match PomodoroService::get_today_records(plan_id) {
        Ok(records) => ApiResponse::success(records),
        Err(e) => ApiResponse::error(e),
    }
}

/// 完成番茄钟
#[command]
pub fn complete_pomodoro_timer_cmd(
    config_id: i64,
    actual_duration: i32
) -> ApiResponse<PomodoroRecord> {
    println!("[Command] complete_pomodoro_timer_cmd: config_id={}, duration={}s",
             config_id, actual_duration);

    match PomodoroService::complete_timer(config_id, actual_duration) {
        Ok(record) => {
            println!("[Success] 番茄钟完成: plan_id={:?}, duration={}s, phase={:?}",
                     record.plan_id, record.duration, record.phase);
            ApiResponse::success(record)
        }
        Err(e) => {
            eprintln!("[Error] 完成番茄钟失败: {}", e);
            ApiResponse::error(e)
        }
    }
}

/// 中断番茄钟
#[command]
pub fn interrupt_pomodoro_timer_cmd(config_id: i64) -> ApiResponse<PomodoroRecord> {
    println!("[Command] interrupt_pomodoro_timer_cmd: config_id={}", config_id);

    match PomodoroService::interrupt_timer(config_id) {
        Ok(record) => ApiResponse::success(record),
        Err(e) => ApiResponse::error(e),
    }
}

/// 获取学习计划统计
#[command]
pub fn get_pomodoro_plan_stats_cmd(plan_id: i64) -> ApiResponse<PlanPomodoroStats> {
    match PomodoroService::get_plan_stats(plan_id) {
        Ok(stats) => ApiResponse::success(stats),
        Err(e) => ApiResponse::error(e),
    }
}

/// 获取今日概览
#[command]
pub fn get_pomodoro_today_overview_cmd() -> ApiResponse<TodayOverview> {
    match PomodoroService::get_today_overview() {
        Ok(overview) => ApiResponse::success(overview),
        Err(e) => ApiResponse::error(e),
    }
}

/// 获取每日统计（最近N天）
#[command]
pub fn get_pomodoro_daily_stats_cmd(plan_id: i64, days: i32) -> ApiResponse<Vec<DailyStat>> {
    match PomodoroService::get_daily_stats(plan_id, days) {
        Ok(stats) => ApiResponse::success(stats),
        Err(e) => ApiResponse::error(e),
    }
}