import { invoke } from '@tauri-apps/api/tauri'
import type { TreeNode, Highlight } from '@/stores/treeStore'

export interface CreateNodeRequest {
  parentId?: number | string
  name: string
  type: 'folder' | 'template' | 'note'
  businessData?: any
}

export interface UpdateNodeRequest {
  name?: string
  content?: string
  collapsed?: boolean
  highlights?: Highlight[]
  businessData?: any
}

// 通用响应处理函数
function handleResponse<T>(result: any): T {
  console.log('API 原始响应:', result)

  if (result && typeof result === 'object' && 'success' in result) {
    if (!result.success) {
      throw new Error(result.message || '请求失败')
    }
    return result.data as T
  }

  return result as T
}

// 获取知识树
export async function getTree(): Promise<TreeNode[]> {
  const result = await invoke<any>('get_tree_nodes_cmd')
  return handleResponse<TreeNode[]>(result)
}

// 获取单个节点
export async function getNode(id: number | string): Promise<TreeNode> {
  const result = await invoke<any>('get_tree_node_cmd', { id })
  return handleResponse<TreeNode>(result)
}

// 创建节点 - 关键修复：字段名映射
export async function createNode(request: CreateNodeRequest): Promise<number> {
  console.log('createNode 请求:', request)

  const result = await invoke<any>('create_tree_node_cmd', {
    request: {
      parentId: request.parentId,
      name: request.name,
      nodeType: request.type,  // 确保这里是 'template'
      businessData: request.businessData
    }
  })

  console.log('createNode 返回:', result)
  return handleResponse<number>(result)
}

// tree.ts - 确保 updateNode 支持这些字段
export async function updateNode(id: number | string, request: UpdateNodeRequest): Promise<void> {
  const params = {
    name: request.name,
    content: request.content,
    highlights: request.highlights,  // 确保传递 highlights
    collapsed: request.collapsed,
    businessData: request.businessData
  }
  console.log("zzzzzzzzzz------>",request.highlights,)
  const result = await invoke<any>('update_tree_node_cmd', {id,
    request:{
      ...params
    }
  })
  handleResponse<void>(result)
}

// 更新业务数据
export async function updateBusinessData(id: number | string, businessData: any): Promise<void> {
  const result = await invoke<any>('update_tree_node_business_data_cmd', {
    id,
    businessData: businessData  // snake_case
  })
  handleResponse<void>(result)
}

// 删除节点
export async function deleteNode(id: number | string): Promise<void> {
  const result = await invoke<any>('delete_tree_node_cmd', { id })
  handleResponse<void>(result)
}

// 移动节点
export async function moveNode(id: number | string, parentId?: number | string): Promise<void> {
  const result = await invoke<any>('move_tree_node_cmd', {
    id,
    parentId: parentId  // snake_case
  })
  handleResponse<void>(result)
}

export const treeApi = {
  getTree,
  getNode,
  createNode,
  updateNode,
  updateBusinessData,
  deleteNode,
  moveNode
}