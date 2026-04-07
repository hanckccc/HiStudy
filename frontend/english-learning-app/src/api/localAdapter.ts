import { invoke } from '@tauri-apps/api/tauri'

// ==================== 类型定义 ====================

export interface PlanTemplate {
  id?: number
  name: string
  description?: string
  task_type?: string
  target?: number
  reward?: number
  disabled: boolean
}

export interface Study {
  id?: number
  topic: string
  note?: string
  duration?: number
  created_at?: string
}

export interface TreeNode {
  id?: number
  parent_id?: number
  name: string
  node_type?: string
  content?: string
  highlights?: string
}

export interface ApiResponse<T> {
  success: boolean
  data?: T
  message?: string
}

export interface CreateTemplateRequest {
  name: string
  description?: string
  task_type?: string
  target?: number
  reward?: number
}

export interface UpdateTemplateRequest {
  id: number
  name: string
  description?: string
  task_type?: string
  target?: number
  reward?: number
  disabled: boolean
}

export interface CreateStudyRequest {
  topic: string
  note?: string
  duration?: number
}

export interface CreateTreeNodeRequest {
  parent_id?: number
  name: string
  node_type?: string
  content?: string
}

export interface UpdateTreeNodeRequest {
  id: number
  name: string
  content?: string
  highlights?: string
}

// ==================== Tauri 环境检测 ====================

/**
 * 检测是否在 Tauri 环境中运行
 */
export function isTauri(): boolean {
  return !!(window as any).__TAURI__
}

// ==================== 核心请求函数 ====================

/**
 * 调用 Tauri 命令
 * @param cmd 命令名称
 * @param args 参数
 * @returns Promise<ApiResponse<T>>
 */
export async function invokeCommand<T>(cmd: string, args?: Record<string, unknown>): Promise<ApiResponse<T>> {
  try {
    console.log(`[Tauri] 调用命令: ${cmd}`, args)
    const result = await invoke<ApiResponse<T>>(cmd, args)
    console.log(`[Tauri] 命令结果:`, result)
    return result
  } catch (error) {
    console.error(`[Tauri] 命令失败: ${cmd}`, error)
    return {
      success: false,
      message: String(error)
    }
  }
}

// ==================== 计划模板 API ====================

export const templateApi = {
  /**
   * 获取所有计划模板
   */
  getAll(): Promise<ApiResponse<PlanTemplate[]>> {
    return invokeCommand('get_templates_cmd')
  },

  /**
   * 创建计划模板
   */
  create(data: CreateTemplateRequest): Promise<ApiResponse<number>> {
    return invokeCommand('create_template_cmd', { request: data })
  },

  /**
   * 更新计划模板
   */
  update(data: UpdateTemplateRequest): Promise<ApiResponse<number>> {
    return invokeCommand('update_template_cmd', { request: data })
  },

  /**
   * 删除计划模板
   */
  delete(id: number): Promise<ApiResponse<number>> {
    return invokeCommand('delete_template_cmd', { id })
  }
}

// ==================== 学习记录 API ====================

export const studyApi = {
  /**
   * 获取所有学习记录
   */
  getAll(): Promise<ApiResponse<Study[]>> {
    return invokeCommand('get_studies_cmd')
  },

  /**
   * 创建学习记录
   */
  create(data: CreateStudyRequest): Promise<ApiResponse<number>> {
    return invokeCommand('create_study_cmd', { request: data })
  },

  /**
   * 删除学习记录
   */
  delete(id: number): Promise<ApiResponse<number>> {
    return invokeCommand('delete_study_cmd', { id })
  }
}

// ==================== 知识树节点 API ====================

export const treeNodeApi = {
  /**
   * 获取所有知识树节点
   */
  getAll(): Promise<ApiResponse<TreeNode[]>> {
    return invokeCommand('get_tree_nodes_cmd')
  },

  /**
   * 创建知识树节点
   */
  create(data: CreateTreeNodeRequest): Promise<ApiResponse<number>> {
    return invokeCommand('create_tree_node_cmd', { request: data })
  },

  /**
   * 更新知识树节点
   */
  update(data: UpdateTreeNodeRequest): Promise<ApiResponse<number>> {
    return invokeCommand('update_tree_node_cmd', { request: data })
  },

  /**
   * 删除知识树节点
   */
  delete(id: number): Promise<ApiResponse<number>> {
    return invokeCommand('delete_tree_node_cmd', { id })
  },

  /**
   * 移动知识树节点
   */
  move(id: number, parentId?: number): Promise<ApiResponse<number>> {
    return invokeCommand('move_tree_node_cmd', { id, parent_id: parentId })
  }
}

// ==================== 兼容 axios API 风格 ====================

/**
 * 统一的请求对象，兼容 axios API
 */
export const localAdapter = {
  /**
   * GET 请求
   */
  async get<T>(url: string): Promise<ApiResponse<T>> {
    const cmd = urlToCommand(url, 'get')
    return invokeCommand(cmd)
  },

  /**
   * POST 请求
   */
  async post<T>(url: string, data?: unknown): Promise<ApiResponse<T>> {
    const cmd = urlToCommand(url, 'post')
    return invokeCommand(cmd, { request: data })
  },

  /**
   * PUT 请求
   */
  async put<T>(url: string, data?: unknown): Promise<ApiResponse<T>> {
    const cmd = urlToCommand(url, 'put')
    return invokeCommand(cmd, { request: data })
  },

  /**
   * DELETE 请求
   */
  async delete<T>(url: string, params?: Record<string, unknown>): Promise<ApiResponse<T>> {
    const cmd = urlToCommand(url, 'delete')
    return invokeCommand(cmd, params)
  }
}

/**
 * URL 映射到 Tauri 命令
 */
function urlToCommand(url: string, method: string): string {
  const mapping: Record<string, string> = {
    'get:/api/templates': 'get_templates_cmd',
    'post:/api/templates': 'create_template_cmd',
    'put:/api/templates': 'update_template_cmd',
    'delete:/api/templates': 'delete_template_cmd',
    'get:/api/studies': 'get_studies_cmd',
    'post:/api/studies': 'create_study_cmd',
    'delete:/api/studies': 'delete_study_cmd',
    'get:/api/tree-nodes': 'get_tree_nodes_cmd',
    'post:/api/tree-nodes': 'create_tree_node_cmd',
    'put:/api/tree-nodes': 'update_tree_node_cmd',
    'delete:/api/tree-nodes': 'delete_tree_node_cmd',
  }

  const key = `${method}:${url}`
  const cmd = mapping[key]
  
  if (!cmd) {
    throw new Error(`未找到 URL 映射: ${key}`)
  }
  
  return cmd
}

export default {
  isTauri,
  invokeCommand,
  templateApi,
  studyApi,
  treeNodeApi,
  localAdapter
}
