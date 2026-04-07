import { invoke } from '@tauri-apps/api/tauri'

export interface StudyItem {
  id?: number
  planId?: number
  topic: string
  duration: number
  note?: string
  createdAt?: string
}

// 获取学习记录列表
export async function getStudyList(): Promise<StudyItem[]> {
  return await invoke('get_studies_cmd')
}

// 获取单个学习记录
export async function getStudyById(id: number): Promise<StudyItem> {
  return await invoke('get_study_cmd', { id })
}

// 创建学习记录
export async function createStudy(study: StudyItem): Promise<number> {
  return await invoke('create_study_cmd', { study })
}

// 删除学习记录
export async function deleteStudy(id: number): Promise<void> {
  await invoke('delete_study_cmd', { id })
}
