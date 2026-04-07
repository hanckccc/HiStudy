# 项目文件清单

## 概述

**打卡学习节节高** - 基于 Tauri + Vue3 + TypeScript 的桌面学习记录应用

## 文件结构

```
HiStudyProject/
├── README.md                    # 项目说明文档
├── BUILD.md                     # 构建和运行指南
├── PROJECT_SUMMARY.md           # 本文件
├── start-dev.sh                 # Linux/macOS 启动脚本
├── start-dev.bat                # Windows 启动脚本
│
├── src-tauri/                   # Rust 后端
│   ├── Cargo.toml               # Rust 依赖配置
│   ├── build.rs                 # Tauri 构建脚本
│   ├── tauri.conf.json          # Tauri 配置文件
│   ├── src/
│   │   ├── main.rs              # 主入口 + Tauri 命令
│   │   ├── db/
│   │   │   └── mod.rs           # SQLite 数据库操作
│   │   └── models/
│   │       └── mod.rs           # 数据模型定义
│   └── icons/                   # 应用图标
│       ├── 32x32.png
│       ├── 128x128.png
│       ├── 128x128@2x.png
│       ├── icon.ico
│       └── icon.icns
│
└── frontend/
    └── english-learning-app/    # Vue3 前端
        ├── index.html           # HTML 入口
        ├── package.json         # Node.js 依赖
        ├── vite.config.ts       # Vite 配置
        ├── tsconfig.json        # TypeScript 配置
        ├── tsconfig.node.json   # Node 类型配置
        └── src/
            ├── main.ts          # 前端入口
            ├── App.vue          # 应用根组件
            ├── vite-env.d.ts    # 类型声明
            ├── api/
            │   └── localAdapter.ts    # Tauri API 适配器
            ├── router/
            │   └── index.ts           # 路由配置
            └── views/
                ├── TreeSpace.vue      # 知识树界面
                ├── StudyList.vue      # 学习记录界面
                └── TemplateList.vue   # 计划模板界面
```

## 核心功能实现

### 1. 数据模型 (Rust)

**文件**: `src-tauri/src/models/mod.rs`

```rust
// 计划模板
struct PlanTemplate {
    id: Option<i64>,
    name: String,
    description: Option<String>,
    task_type: Option<String>,
    target: Option<i64>,
    reward: Option<i64>,
    disabled: bool,
}

// 学习记录
struct Study {
    id: Option<i64>,
    topic: String,
    note: Option<String>,
    duration: Option<i64>,
    created_at: Option<String>,
}

// 知识树节点
struct TreeNode {
    id: Option<i64>,
    parent_id: Option<i64>,
    name: String,
    node_type: Option<String>,
    content: Option<String>,
    highlights: Option<String>,
}
```

### 2. Tauri 命令 (Rust)

**文件**: `src-tauri/src/main.rs`

- **计划模板**: `get_templates_cmd`, `create_template_cmd`, `update_template_cmd`, `delete_template_cmd`
- **学习记录**: `get_studies_cmd`, `create_study_cmd`, `delete_study_cmd`
- **知识树节点**: `get_tree_nodes_cmd`, `create_tree_node_cmd`, `update_tree_node_cmd`, `delete_tree_node_cmd`, `move_tree_node_cmd`

### 3. 数据库操作 (Rust)

**文件**: `src-tauri/src/db/mod.rs`

- SQLite 数据库初始化
- CRUD 操作封装
- 树形结构构建

### 4. API 适配器 (TypeScript)

**文件**: `frontend/english-learning-app/src/api/localAdapter.ts`

- `isTauri()`: 检测 Tauri 环境
- `invokeCommand()`: 统一请求函数
- `templateApi`: 计划模板 API
- `studyApi`: 学习记录 API
- `treeNodeApi`: 知识树节点 API
- `localAdapter`: 兼容 axios API 风格

### 5. 前端界面 (Vue3)

**知识树** (`TreeSpace.vue`):
- 可拖拽的知识树结构
- 节点增删改查
- 内容编辑和高亮标记
- 节点类型：文件夹、文档、知识点、问题、笔记

**学习记录** (`StudyList.vue`):
- 添加学习记录
- 时间线展示
- 统计信息（总记录数、总时长、今日记录）
- 删除记录

**计划模板** (`TemplateList.vue`):
- 创建/编辑/删除模板
- 任务类型、目标值、奖励设置
- 启用/禁用模板

## 技术栈

### 后端
- **Tauri**: 1.5
- **Rust**: 1.70+
- **SQLite**: rusqlite 0.30
- **序列化**: serde, serde_json

### 前端
- **Vue**: 3.4
- **TypeScript**: 5.3
- **Vite**: 5.0
- **Element Plus**: 2.5
- **Vue Router**: 4.2

## 构建命令

```bash
# 开发模式
cargo tauri dev

# 生产构建
cargo tauri build
```

或使用启动脚本：
```bash
# Linux/macOS
./start-dev.sh

# Windows
start-dev.bat
```

## 数据库位置

SQLite 数据库文件保存在应用数据目录：
- **Windows**: `%APPDATA%/com.histudy.app/histudy.db`
- **macOS**: `~/Library/Application Support/com.histudy.app/histudy.db`
- **Linux**: `~/.local/share/com.histudy.app/histudy.db`

## 类型安全

- ✅ TypeScript 严格模式
- ✅ Rust 强类型
- ✅ 完整的接口类型定义
- ✅ 错误处理封装

## 特性

- ✅ 无登录认证，打开即用
- ✅ 本地数据存储（SQLite）
- ✅ Tauri 命令调用
- ✅ 完善的错误处理
- ✅ 日志输出
- ✅ 响应式界面
- ✅ 中文本地化

## 代码统计

- **Rust 代码**: ~800 行
- **TypeScript/Vue 代码**: ~1500 行
- **配置文件**: ~200 行
- **总计**: ~2500 行

## 许可证

MIT License
