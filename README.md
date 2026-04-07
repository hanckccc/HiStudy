# 打卡学习节节高

基于 Tauri + Vue3 + TypeScript 的本地学习记录桌面应用。

## 技术栈

- **后端**: Tauri (Rust)
- **前端**: Vue3 + TypeScript + Vite
- **UI 组件库**: Element Plus
- **数据库**: SQLite (通过 rusqlite)

## 项目结构

```
HiStudyProject/
├── src-tauri/              # Tauri Rust 后端
│   ├── src/
│   │   ├── main.rs         # 主入口
│   │   ├── db/
│   │   │   └── mod.rs      # 数据库操作
│   │   └── models/
│   │       └── mod.rs      # 数据模型
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
└── frontend/
    └── english-learning-app/  # Vue3 前端
        ├── src/
        │   ├── views/
        │   │   ├── TreeSpace.vue      # 主界面：知识树
        │   │   ├── StudyList.vue      # 学习记录
        │   │   └── TemplateList.vue   # 计划模板
        │   ├── api/
        │   │   └── localAdapter.ts    # Tauri 调用适配器
        │   ├── router/
        │   │   └── index.ts
        │   ├── App.vue
        │   └── main.ts
        ├── package.json
        └── vite.config.ts
```

## 核心功能

### 1. 数据模型

- **PlanTemplate**: 计划模板（名称、描述、任务类型、目标、奖励、禁用状态）
- **Study**: 学习记录（主题、笔记、时长、创建时间）
- **TreeNode**: 知识树节点（父节点、名称、类型、内容、高亮标记）

### 2. Tauri 命令

- 计划模板: `get_templates_cmd`, `create_template_cmd`, `update_template_cmd`, `delete_template_cmd`
- 学习记录: `get_studies_cmd`, `create_study_cmd`, `delete_study_cmd`
- 知识树节点: `get_tree_nodes_cmd`, `create_tree_node_cmd`, `update_tree_node_cmd`, `delete_tree_node_cmd`, `move_tree_node_cmd`

### 3. 前端 API 适配器

- 检测 Tauri 环境: `isTauri()`
- 统一请求函数: `invokeCommand(cmd, args)`
- 命令映射: 将 HTTP URL 映射到 Tauri 命令
- 兼容 axios API: `get/post/put/delete`

## 构建和运行

### 前置要求

- Rust 1.70+
- Node.js 18+

### 安装依赖

```bash
# 安装前端依赖
cd frontend/english-learning-app
npm install

# 返回项目根目录
cd ../..
```

### 开发模式

```bash
# 在项目根目录运行
cargo tauri dev
```

### 构建生产版本

```bash
# 在项目根目录运行
cargo tauri build
```

## 特性

- ✅ 无登录认证，打开即用
- ✅ 本地数据存储（SQLite）
- ✅ Tauri 命令调用（前端通过 invoke 调用 Rust 命令）
- ✅ 类型安全（TypeScript 严格类型）
- ✅ 完善的错误处理和日志输出

## 数据库

SQLite 数据库文件位于应用数据目录：
- Windows: `%APPDATA%/com.histudy.app/histudy.db`
- macOS: `~/Library/Application Support/com.histudy.app/histudy.db`
- Linux: `~/.local/share/com.histudy.app/histudy.db`

### 数据表

- `plans`: 计划模板
- `studies`: 学习记录
- `tree_nodes`: 知识树节点
"# HiStudy" 
