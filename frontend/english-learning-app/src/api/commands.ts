// src/api/commands.ts
// 集中管理所有 Tauri 命令常量，消除硬编码

export const TAURI_COMMANDS = {
    // 计划模板
    TEMPLATE: {
        GET_ALL: 'get_templates_cmd',
        CREATE: 'create_template_cmd',
        UPDATE: 'update_template_cmd',
        DELETE: 'delete_template_cmd',
        GET_BY_ID: "get_template_cmd"
    },
    // 学习记录
    STUDY: {
        GET_ALL: 'get_studies_cmd',
        CREATE: 'create_study_cmd',
        DELETE: 'delete_study_cmd',
    },
    // 知识树节点
    TREE_NODE: {
        GET_ALL: 'get_tree_nodes_cmd',
        CREATE: 'create_tree_node_cmd',
        UPDATE: 'update_tree_node_cmd',
        DELETE: 'delete_tree_node_cmd',
        MOVE: 'move_tree_node_cmd',
    },
    // 文档生成
    DOCUMENT: {
        GENERATE: 'generate_document_cmd',
        PARSE_DOCX: 'parse_docx_cmd',
    },
    // 番茄钟
    POMODORO: {
        // 配置管理
        GET_BY_PLAN: 'get_pomodoros_by_plan_cmd',
        GET_BY_ID: 'get_pomodoro_by_id_cmd',
        CREATE: 'create_pomodoro_cmd',
        UPDATE: 'update_pomodoro_cmd',
        DELETE: 'delete_pomodoro_cmd',
        UPDATE_SORT: 'update_pomodoro_sort_cmd',

        // 计时器控制
        START_TIMER: 'start_pomodoro_timer_cmd',
        PAUSE_TIMER: 'pause_pomodoro_timer_cmd',
        RESUME_TIMER: 'resume_pomodoro_timer_cmd',
        STOP_TIMER: 'stop_pomodoro_timer_cmd',
        COMPLETE_TIMER: 'complete_pomodoro_timer_cmd',
        INTERRUPT_TIMER: 'interrupt_pomodoro_timer_cmd',
        GET_TIMER_STATE: 'get_pomodoro_timer_state_cmd',

        // 休息模式（新增）
        START_BREAK: 'start_pomodoro_break_cmd',
        COMPLETE_BREAK: 'complete_pomodoro_break_cmd',
        SKIP_BREAK: 'skip_pomodoro_break_cmd',

        // 统计查询
        GET_PLAN_STATS: 'get_pomodoro_plan_stats_cmd',
        GET_TODAY_OVERVIEW: 'get_pomodoro_today_overview_cmd',
        GET_DAILY_STATS: 'get_pomodoro_daily_stats_cmd',
    },
    // 记忆系统（新增）
    MEMORY: {
        // 高亮管理（新增）
        CREATE_HIGHLIGHT: 'create_highlight_cmd',
        GET_HIGHLIGHTS: 'get_highlights_cmd',
        DELETE_HIGHLIGHT: 'delete_highlight_cmd',
        BATCH_DELETE_HIGHLIGHTS: 'batch_delete_highlights_cmd',

        // 单元管理
        CREATE_UNIT: 'create_memory_unit_cmd',
        BATCH_CREATE_UNITS: 'batch_create_memory_units_cmd',

        // 复习调度
        GET_DUE_UNITS: 'get_due_memory_units_cmd',
        SUBMIT_REVIEW: 'submit_memory_review_cmd',

        // 会话管理
        CREATE_SESSION: 'create_review_session_cmd',

        // 统计
        GET_DASHBOARD: 'get_memory_dashboard_cmd',

        // 计划-笔记关联
        LINK_NOTE: 'link_note_to_plan_cmd',
        GET_LINKED_NOTES: 'get_linked_notes_cmd',

        // 新增：高亮与卡片关联查询
        GET_HIGHLIGHT_UNIT_MAPPINGS: 'get_highlight_unit_mappings_cmd',
        GET_MEMORY_UNITS_BY_NODE: 'get_memory_units_by_node_cmd',
    },
} as const;

// 命令类型推导
type CommandValue = typeof TAURI_COMMANDS[keyof typeof TAURI_COMMANDS][keyof typeof TAURI_COMMANDS[keyof typeof TAURI_COMMANDS]];