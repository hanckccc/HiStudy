// src/api/types.ts

// ==================== 基础类型 ====================

export type NodeType = 'folder' | 'template' | 'note';
export type TaskType = 'reading' | 'practice' | 'review' | 'exam';
export type PlanFrequency = 'daily' | 'weekly' | 'monthly';

// API 响应
export interface ApiSuccessResponse<T> {
    success: true;
    data: T;
    message?: string;
}

export interface ApiErrorResponse {
    success: false;
    message: string;
}

export type ApiResponse<T> = ApiSuccessResponse<T> | ApiErrorResponse;

// ==================== 高亮系统类型 ====================

export type HighlightColor = 'yellow' | 'green' | 'red' | 'blue';

// 高亮颜色配置（带SRS参数）
export const HIGHLIGHT_COLORS = {
    yellow: { label: '重点', srsInterval: 1, srsEase: 2.3, color: '#f59e0b' },
    green: { label: '掌握', srsInterval: 3, srsEase: 2.5, color: '#10b981' },
    red: { label: '难点', srsInterval: 1, srsEase: 2.0, color: '#ef4444' },
    blue: { label: '疑问', srsInterval: 1, srsEase: 2.2, color: '#3b82f6' },
} as const;

// 高亮（数据库实体）
export interface Highlight {
    id: number;
    nodeId: number;
    text: string;
    color: HighlightColor;
    contextBefore?: string;
    contextAfter?: string;
    startPos?: number;
    endPos?: number;
    createdAt: string;
}

// 带卡片状态的高亮（前端扩展）
export interface HighlightWithCardStatus extends Highlight {
    selected?: boolean;
    hasMemoryUnit?: boolean;
    memoryUnitId?: number;
}

// 创建高亮请求
export interface CreateHighlightRequest {
    node_id: number;
    text: string;
    color: HighlightColor;
    context_before?: string;
    context_after?: string;
    start_pos?: number;
    end_pos?: number;
}

// 批量删除高亮请求
export interface BatchDeleteHighlightsRequest {
    highlight_ids: number[];
}

// ==================== 知识树类型 ====================

// 原始树节点（后端返回）
export interface RawTreeNode {
    id: number | string;
    name: string;
    nodeType?: string;
    type?: string;
    parentId?: number | string;
    children?: RawTreeNode[];
    collapsed?: boolean;
    content?: string;
    highlights?: string | Highlight[];
    highlightCount?: number;
    businessData?: string | Record<string, unknown>;
    refId?: number | string;
    createdAt?: string;
    updatedAt?: string;
}

// 前端树节点
export interface TreeNode {
    id: number | string;
    name: string;
    nodeType: NodeType;
    parentId?: number | string;
    children?: TreeNode[];
    collapsed: boolean;
    content: string;
    highlightsData: Highlight[];
    highlightCount: number;
    businessData?: Record<string, unknown>;
    refId?: number | string;
    createdAt?: string;
    updatedAt?: string;
}

// 创建节点载荷
export interface CreateNodePayload {
    parentId?: number | string | null;
    name: string;
    nodeType: NodeType;
    content?: string;
    businessData?: Record<string, unknown>;
}

// 更新节点载荷
export interface UpdateNodePayload {
    id: number | string;
    name: string;
    content?: string;
    highlights?: string | Highlight[];
    collapsed?: boolean;
}

// ==================== 计划模板类型 ====================

export interface PlanTemplate {
    id: number;
    planName: string;
    description: string;
    taskType: TaskType;
    targetValue: number;
    rewardPoints: number;
    planFrequency: PlanFrequency;
    disabled: boolean;
    createdAt: string;
    updatedAt: string;
}

// ==================== 学习记录类型 ====================

export interface StudyRecord {
    id: number;
    topic: string;
    note?: string;
    duration: number;
    planRefId?: number;
    createdAt: string;
}

// ==================== 文档导入导出类型 ====================

export type ExportFormat = 'pdf' | 'word' | 'markdown' | 'txt' | 'anki';

export interface DocumentGenerationRequest {
    topic: string;
    format: Exclude<ExportFormat, 'markdown' | 'txt'>;
    paragraphs: ParagraphContent[];
}

export interface ParagraphContent {
    lines: LineContent[];
}

export interface LineContent {
    text: string;
    highlights: HighlightInfo[];
}

export interface HighlightInfo {
    text: string;
    color: HighlightColor;
    difficulty: 'easy' | 'medium' | 'hard';
}

export interface DocumentGenerationResponse {
    data: string;
    format: string;
    filename: string;
}

export interface ImportResult {
    content: string;
    title?: string;
}

// ==================== 番茄钟类型 ====================

export type PomodoroType = 'study' | 'sport' | 'meditation' | 'other';
export type PomodoroStatus = 'idle' | 'running' | 'paused' | 'completed' | 'interrupted';
export type PomodoroPhase = 'focus' | 'shortBreak' | 'longBreak' | 'idle';
export type BreakType = 'short' | 'long';

export interface PomodoroConfig {
    id: number;
    planId: number;
    name: string;
    type: PomodoroType;
    duration: number;
    break_duration: number;
    use_default_music: boolean;
    music_url?: string;
    sort_order: number;
    created_at: string;
    updated_at: string;
}

export interface PomodoroTimerState {
    config_id: number;
    status: PomodoroStatus;
    phase: PomodoroPhase;
    remaining_seconds: number;
    total_seconds: number;
    started_at?: string;
    paused_at?: string;
    completed_focus_count: number;
    total_focus_count: number;
    short_break_duration: number;
    long_break_duration: number;
    focus_count_before_long_break: number;
    current_phase_duration: number;
}

export interface MusicConfig {
    type: PomodoroType;
    name: string;
    url: string;
    icon: string;
}

export interface CreatePomodoroRequest {
    name: string;
    type: PomodoroType;
    duration?: number;
    breakDuration?: number;
    musicUrl?: string;
    useDefaultMusic?: boolean;
    planId: number;
}

export interface UpdatePomodoroRequest {
    id: number;
    name?: string;
    type?: PomodoroType;
    duration?: number;
    breakDuration?: number;
    musicUrl?: string;
    useDefaultMusic?: boolean;
}

export interface PomodoroRecord {
    id: number;
    configId: number;
    planId?: number;
    duration: number;
    targetDuration: number;
    status: 'completed' | 'interrupted' | 'cancelled';
    startedAt: string;
    endedAt?: string;
    note?: string;
    phase?: string;
}

export interface PlanPomodoroStats {
    plan_id: number;
    plan_name: string;
    today_completed: number;
    today_minutes: number;
    total_completed: number;
    total_minutes: number;
    active_configs: number;
    week_completed: number;
    streak_days: number;
}

export interface DailyStat {
    date: string;
    total_count: number;
    total_minutes: number;
    interrupted_count: number;
}

export interface TodayOverview {
    total_pomodoros: number;
    total_minutes: number;
    completed_plans: number;
}

export interface StartBreakRequest {
    configId: number;
    breakType: BreakType;
    durationSeconds: number;
}

export interface PhaseTransitionResponse {
    previousPhase: PomodoroPhase;
    currentPhase: PomodoroPhase;
    timerState: PomodoroTimerState;
    restDuration: number;
}

// ==================== 记忆系统核心类型 ====================

export type MemoryStatus = 'new' | 'learning' | 'review' | 'mastered' | 'lapsed';

export interface SrsData {
    intervalDays: number;
    repetitionCount: number;
    easeFactor: number;
    nextReview: string;
    lastReview?: string;
}

export interface MemoryStats {
    totalReviews: number;
    correctStreak: number;
    maxStreak: number;
    avgResponseMs?: number;
}

export interface MemoryUnit {
    id: number;
    highlightId: number;
    nodeId: number;
    planId?: number;
    question: string;
    answer: string;
    fullContext?: string;
    sourceColor: HighlightColor;
    aiGenerated: boolean;
    aiVariantOf?: number;
    srs: SrsData;
    status: MemoryStatus;
    stats: MemoryStats;
    createdAt: string;
    updatedAt: string;
}

export interface ReviewLog {
    id: number;
    unitId: number;
    sessionId: string;
    presentedAt: string;
    revealedAt?: string;
    ratedAt: string;
    responseTimeMs?: number;
    qualityScore: number;
    previousInterval: number;
    newInterval: number;
    previousEase: number;
    newEase: number;
    previousStatus: string;
    newStatus: string;
    pomodoroSessionId?: number;
}

export interface ReviewSession {
    id: string;
    planId?: number;
    startedAt: string;
    endedAt?: string;
    stats: SessionStats;
    linkedPomodoroConfigId?: number;
}

export interface SessionStats {
    totalUnits: number;
    completedUnits: number;
    correctCount: number;
    hardCount: number;
    totalTimeMs?: number;
}

export interface SessionProgress {
    completed: number;
    total: number;
    correctRate: number;
    estimatedRemainingMs: number;
}

export interface LinkedNoteSummary {
    nodeId: number;
    nodeName: string;
    totalUnits: number;
    dueUnits: number;
    masteredRate: number;
}

export interface MemoryDashboardStats {
    totalUnits: number;
    masteredUnits: number;
    learningUnits: number;
    newUnits: number;
    lapsedUnits: number;
    dueToday: number;
    dueTomorrow: number;
    dueThisWeek: number;
    masteryRate: number;
    reviewsToday: number;
    reviewsThisWeek: number;
    correctRate7d: number;
}

// ==================== 记忆系统API请求/响应类型 ====================

export interface CreateMemoryUnitRequest {
    highlightId: number;
    nodeId: number;
    planId?: number;
}

export interface BatchCreateMemoryUnitsRequest {
    node_id: number;
    highlight_ids: number[];
    plan_id?: number;
}

export interface SubmitReviewRequest {
    unitId: number;
    qualityScore: number;
    responseTimeMs?: number;
    revealed: boolean;
    sessionId: string;
    pomodoroSessionId?: number;
}

export interface SubmitReviewResponse {
    unit: MemoryUnit;
    nextDue?: string;
    sessionProgress: SessionProgress;
}

export interface DueReviewResponse {
    totalDue: number;
    newCount: number;
    reviewCount: number;
    lapsedCount: number;
    estimatedMinutes: number;
    units: MemoryUnit[];
}

export interface LinkNoteRequest {
    planId: number;
    nodeId: number;
}

// ==================== 前端业务类型 ====================

export type CardState = 'question' | 'answer' | 'rating' | 'transition';

export const QUALITY_RATINGS = [
    { score: 0, label: '完全不会', desc: 'blackout', color: '#ef4444', shortcut: '0' },
    { score: 1, label: '几乎不会', desc: '错误答案，正确答案很熟悉', color: '#f97316', shortcut: '1' },
    { score: 2, label: '困难', desc: '错误答案，正确答案有点印象', color: '#f59e0b', shortcut: '2' },
    { score: 3, label: '一般', desc: '正确答案，但回想困难', color: '#3b82f6', shortcut: '3' },
    { score: 4, label: '顺利', desc: '正确答案，回想有点犹豫', color: '#10b981', shortcut: '4' },
    { score: 5, label: '完美', desc: '完美回想，毫不犹豫', color: '#059669', shortcut: '5' },
] as const;

export type ReviewMode = 'normal' | 'pomodoro-linked' | 'cram' | 'filtered';
export type ClozeDisplayMode = 'hide' | 'show' | 'hint';

export interface MiniWindowState {
    visible: boolean;
    unit?: MemoryUnit;
    sessionId?: string;
    cardState: CardState;
    startTime: number;
}

export interface MemorySettings {
    dailyNewCardsLimit: number;
    dailyReviewLimit: number;
    enableAutoAudio: boolean;
    enableKeyboardShortcuts: boolean;
    defaultClozeMode: ClozeDisplayMode;
    pomodoroAutoLink: boolean;
}

export interface Mask {
    id: string;
    x: number;
    y: number;
    width: number;
    height: number;
    color: 'yellow' | 'green' | 'red' | 'blue';
    text: string;
    revealed: boolean;
    createdAt: number;
}

// 在 document.ts 或 types.ts 中添加
export interface FormattedSegment {
    text: string;
    isMasked: boolean;
    color?: string;
    difficulty?: 'easy' | 'medium' | 'hard';
    // 格式属性
    bold?: boolean;
    italic?: boolean;
    heading?: 1 | 2 | 3 | 4 | 5 | 6;  // H1-H6
    align?: 'left' | 'center' | 'right';
    list?: 'bullet' | 'ordered';
}

export interface FormattedParagraph {
    segments: FormattedSegment[];
    align?: 'left' | 'center' | 'right';
    heading?: 1 | 2 | 3 | 4 | 5 | 6;
    listType?: 'bullet' | 'ordered';
    indent?: number;
}

// src/api/types.ts

// ==================== RAG 系统类型 ====================

export interface SearchRequest {
    query: string;
    topK?: number;
    filterNodeIds?: number[];
}

export interface SearchResult {
    chunkId: string;
    nodeId: number;
    content: string;
    score: number;
    metadata: {
        title: string;
        chunkIndex: number;
        [key: string]: any;
    };
    suggestedColor: 'yellow' | 'red' | 'blue' | 'green';
}

export interface ClozeSuggestion {
    text: string;
    contextBefore: string;
    contextAfter: string;
    relevanceScore: number;
    suggestedColor: 'yellow' | 'red' | 'blue' | 'green';
}

export interface SearchResponse {
    query: string;
    results: SearchResult[];
    suggestions: ClozeSuggestion[];
    queryEmbeddingTimeMs: number;
    searchTimeMs: number;
}