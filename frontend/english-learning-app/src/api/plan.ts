import { invoke } from '@tauri-apps/api/tauri'

export interface PlanTemplate {
  id?: number
  planName: string
  taskType: string
  planFrequency: string
  targetValue: number
  rewardPoints: number
  penaltyPoints: number
  description?: string
  disabled?: boolean
  createdAt?: string
  updatedAt?: string
}

// 获取所有计划模板
export async function getTemplateList(): Promise<PlanTemplate[]> {
  console.log('调用 get_templates_cmd')
  const result = await invoke<any>('get_templates_cmd')
  console.log('get_templates_cmd 返回:', result)

  // 处理包装格式
  if (result && typeof result === 'object' && 'success' in result) {
    if (!result.success) {
      throw new Error(result.message || '获取失败')
    }
    return result.data || []
  }

  return result || []
}


// 获取单个计划模板
export async function getTemplateById(id: number): Promise<PlanTemplate> {
  console.log('调用 get_template_cmd, id:', id)
  const result = await invoke<any>('get_template_cmd', { id })
  console.log('get_template_cmd 返回:', result)

  // 处理包装格式 { success: true, data: {...}, message: null }
  if (result && typeof result === 'object' && 'success' in result) {
    if (!result.success) {
      throw new Error(result.message || '获取失败')
    }
    if (!result.data) {
      throw new Error('模板不存在')
    }
    return result.data
  }

  // 兼容直接返回对象的格式
  if (!result) {
    throw new Error('模板不存在')
  }
  return result
}

// 创建计划模板
export async function createTemplate(template: PlanTemplate): Promise<number> {
  console.log('调用 create_template_cmd，参数:', { template })
  const result = await invoke<any>('create_template_cmd', { template })
  console.log('create_template_cmd 返回:', result)

  // 处理包装格式 { success: true, data: id, message: null }
  if (result && typeof result === 'object' && 'success' in result) {
    if (!result.success) {
      throw new Error(result.message || '创建失败')
    }
    return result.data
  }

  // 兼容直接返回 id 的格式
  return result
}

// 更新计划模板
export async function updateTemplate(id: number, template: Partial<PlanTemplate>): Promise<void> {
  console.log('updateTemplate 调用:', { id, template })

  // 移除 id，避免冲突
  const { id: _, ...templateWithoutId } = template

  const result = await invoke<any>('update_template_cmd', {
    request: {
      id,
      template: templateWithoutId
    }
  })

  if (result && typeof result === 'object' && 'success' in result && !result.success) {
    throw new Error(result.message || '更新失败')
  }
}

// 删除计划模板
export async function deleteTemplate(id: number): Promise<void> {
  console.log('调用 delete_template_cmd，参数:', { id })
  const result = await invoke<any>('delete_template_cmd', { id })

  // 处理错误
  if (result && typeof result === 'object' && 'success' in result && !result.success) {
    throw new Error(result.message || '删除失败')
  }
}

// 根据 ref_id 获取计划详情
export async function getPlanByRefId(refId: number): Promise<PlanTemplate> {
  console.log('调用 get_plan_by_ref_id_cmd, refId:', refId)
  const result = await invoke<any>('get_plan_by_ref_id_cmd', { refId })

  if (result && typeof result === 'object' && 'success' in result) {
    if (!result.success) {
      throw new Error(result.message || '获取失败')
    }
    return result.data
  }

  return result
}