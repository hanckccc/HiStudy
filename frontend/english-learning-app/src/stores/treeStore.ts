import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

// ==================== 类型定义 ====================

export interface Highlight {
  id: number
  text: string
  color: 'yellow' | 'green' | 'red' | 'blue'
  timestamp?: string
  contextBefore?: string
  contextAfter?: string
  startPos?: number
  endPos?: number
}

// 后端返回的原始数据格式
export interface RawTreeNode {
  id: number | string
  name: string
  nodeType?: string  // 后端返回的是 nodeType
  type?: string      // 前端使用的是 type
  parentId?: number | string
  children?: RawTreeNode[]
  collapsed?: boolean
  content?: string
  highlights?: any[]
  highlightCount?: number
  businessData?: any
  refId?: number | string
  createdAt?: string
  updatedAt?: string
}

export interface TreeNode {
  id: number | string
  name: string
  nodeType: 'folder' | 'template' | 'note'
  parentId?: number | string
  children?: TreeNode[]
  collapsed?: boolean
  content?: string
  highlightsData?: Highlight[]
  highlightCount?: number
  businessData?: any
  refId?: number | string
  createdAt?: string
  updatedAt?: string
}

export interface CreateNodeData {
  id?: number | string
  content?: string
  businessData?: any
}

// ==================== 辅助函数：转换后端数据到前端格式 ====================

function convertRawNodeToNode(raw: RawTreeNode): TreeNode {
  const nodeType = raw.nodeType || raw.type || 'note'

  // 关键修复：解析 highlights（可能是 JSON 字符串或数组）
  let highlightsData: Highlight[] = []
  if (raw.highlights) {
    if (Array.isArray(raw.highlights)) {
      highlightsData = raw.highlights
    } else if (typeof raw.highlights === 'string') {
      try {
        const parsed = JSON.parse(raw.highlights)
        highlightsData = Array.isArray(parsed) ? parsed : []
      } catch (e) {
        console.warn('解析 highlights 失败:', raw.highlights)
        highlightsData = []
      }
    }
  }
  // 解析 businessData
  let businessData = raw.businessData;
  if (raw.businessData) {
    try {
      businessData = JSON.parse(businessData);
    } catch (e) {
      console.warn('解析 businessData 失败:', businessData);
      businessData = {};
    }
  }

  console.log('convertRawNodeToNode:', {
    id: raw.id,
    highlights: raw.highlights,
    highlightsData,
    businessData
  })

  return {
    id: raw.id,
    name: raw.name,
    nodeType: nodeType as 'folder' | 'template' | 'note',
    parentId: raw.parentId,
    children: raw.children ? raw.children.map(convertRawNodeToNode) : undefined,
    collapsed: raw.collapsed ?? false,
    content: raw.content || '',
    highlightsData,  // 解析后的数组
    highlightCount: highlightsData.length,
    businessData: businessData,
    refId: raw.refId,
    createdAt: raw.createdAt,
    updatedAt: raw.updatedAt
  }
}

// ==================== Store ====================

export const useTreeStore = defineStore('tree', () => {
  // 状态
  const treeData = ref<TreeNode[]>([])
  const activeNodeId = ref<number | string>('')
  const loading = ref(false)
  const allNodes = computed(() => {
    const nodes: TreeNode[] = [];
    const traverse = (treeNodes: TreeNode[]) => {
      treeNodes.forEach(node => {
        nodes.push(node);
        if (node.children) {
          traverse(node.children);
        }
      });
    };
    traverse(treeData.value);
    return nodes;
  });

// 获取计划节点
  const getPlanNodes = computed(() => {
    return allNodes.value.filter(n => n.nodeType === 'template');
  });

// 加载树数据
  const loadTreeData = async () => {
    if (treeData.value.length > 0) return;

    loading.value = true;
    try {
      const { invoke } = await import('@tauri-apps/api/tauri');
      const result = await invoke('get_tree_nodes_cmd');
      // 处理 ApiResponse 包装
      const rawData = (result as any).data || result;
      initTree(rawData as RawTreeNode[]);
    } catch (error) {
      console.error('加载树数据失败:', error);
      throw error;
    } finally {
      loading.value = false;
    }
  };
  // 计算属性
  const activeNode = computed(() => {
    return findNodeById(treeData.value, activeNodeId.value)
  })

  // 方法
  function initTree(rawData: RawTreeNode[]) {

    console.log('initTree 原始数据:', rawData)

    // 第一步：转换为前端格式（扁平数组）
    const flatNodes = rawData.map(convertRawNodeToNode)
    console.log('initTree 转换后（扁平）:', flatNodes)

    // 第二步：构建树形结构
    const tree = buildTree(flatNodes)
    console.log('initTree 构建树后:', tree)

    treeData.value = tree
  }
  function buildTree(nodes: TreeNode[]): TreeNode[] {
    const nodeMap = new Map<string | number, TreeNode>()
    const roots: TreeNode[] = []

    // 先创建映射
    nodes.forEach(node => {
      nodeMap.set(node.id, { ...node, children: [] })
    })

    // 构建父子关系
    nodes.forEach(node => {
      const treeNode = nodeMap.get(node.id)!
      if (node.parentId && nodeMap.has(node.parentId)) {
        // 有父节点，添加到父节点的 children
        const parent = nodeMap.get(node.parentId)!
        if (!parent.children) {
          parent.children = []
        }
        parent.children.push(treeNode)
      } else {
        // 没有父节点，作为根节点
        roots.push(treeNode)
      }
    })

    return roots
  }
  function setActiveNode(id: number | string) {
    activeNodeId.value = id
  }

  function toggleNode(id: number | string) {
    const node = findNodeById(treeData.value, id)
    if (node) {
      node.collapsed = !node.collapsed
    }
  }

  function addNode(parentId: number | string | null, node: TreeNode) {
    if (parentId === null) {
      treeData.value.push(node)
    } else {
      const parent = findNodeById(treeData.value, parentId)
      if (parent) {
        if (!parent.children) {
          parent.children = []
        }
        parent.children.push(node)
      }
    }
  }

  function removeNode(id: number | string) {
    removeNodeFromTree(treeData.value, id)
    if (activeNodeId.value === id) {
      activeNodeId.value = ''
    }
  }

  function updateNode(id: number | string, updates: Partial<TreeNode>) {
    const node = findNodeById(treeData.value, id)
    if (node) {
      Object.assign(node, updates)
    }
  }

  function addHighlight(nodeId: number | string, highlight: Omit<Highlight, 'id'>): boolean {
    const node = findNodeById(treeData.value, nodeId)
    if (!node) return false

    if (!node.highlightsData) {
      node.highlightsData = []
    }

    // 检查是否已存在
    const exists = node.highlightsData.some(h => h.text === highlight.text)
    if (exists) return false

    const newHighlight: Highlight = {
      ...highlight,
      id: Date.now(),
      timestamp: new Date().toISOString()
    }

    node.highlightsData.push(newHighlight)
    node.highlightCount = (node.highlightCount || 0) + 1

    return true
  }

  function removeHighlight(nodeId: number | string, highlightId: number): boolean {
    const node = findNodeById(treeData.value, nodeId)
    if (!node || !node.highlightsData) return false

    const index = node.highlightsData.findIndex(h => h.id === highlightId)
    if (index === -1) return false

    node.highlightsData.splice(index, 1)
    node.highlightCount = Math.max(0, (node.highlightCount || 0) - 1)

    return true
  }

  return {
    treeData,
    activeNodeId,
    loading,
    activeNode,
    initTree,
    setActiveNode,
    toggleNode,
    addNode,
    removeNode,
    updateNode,
    addHighlight,
    removeHighlight,
    allNodes,
    getPlanNodes,
    loadTreeData,
  }
})

// ==================== 辅助函数 ====================

function findNodeById(nodes: TreeNode[], id: number | string): TreeNode | null {
  for (const node of nodes) {
    if (node.id === id) {
      return node
    }
    if (node.children) {
      const found = findNodeById(node.children, id)
      if (found) return found
    }
  }
  return null
}

function removeNodeFromTree(nodes: TreeNode[], id: number | string): boolean {
  const index = nodes.findIndex(n => n.id === id)
  if (index !== -1) {
    nodes.splice(index, 1)
    return true
  }

  for (const node of nodes) {
    if (node.children) {
      const removed = removeNodeFromTree(node.children, id)
      if (removed) return true
    }
  }

  return false
}

export function createNode(
    nodeType: 'folder' | 'template' | 'note',
    name: string,
    parentId?: number | string,
    data?: CreateNodeData
): TreeNode {
  const node: TreeNode = {
    id: data?.id || Date.now(),
    name,
    nodeType,  // 确保 type 被正确设置
    parentId,
    children: nodeType === 'folder' ? [] : undefined,
    collapsed: false,
    createdAt: new Date().toISOString()
  }

  if (nodeType === 'note') {
    node.content = data?.content || ''
    node.highlightsData = []
    node.highlightCount = 0
  }

  if (data?.businessData) {
    node.businessData = data.businessData
  }

  return node
}