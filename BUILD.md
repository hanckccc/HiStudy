# 构建和运行指南

## 环境要求

- **Rust**: 1.70 或更高版本
- **Node.js**: 18 或更高版本
- **npm**: 9 或更高版本

## 快速开始

### 1. 克隆/下载项目

```bash
cd HiStudyProject
```

### 2. 安装前端依赖

```bash
cd frontend/english-learning-app
npm install
cd ../..
```

### 3. 安装 Tauri CLI

```bash
cargo install tauri-cli
```

### 4. 运行开发服务器

```bash
cargo tauri dev
```

这将启动：
- Vite 开发服务器（前端）
- Tauri 桌面应用窗口

### 5. 构建生产版本

```bash
cargo tauri build
```

构建输出将位于：
- **Windows**: `src-tauri/target/release/bundle/`
- **macOS**: `src-tauri/target/release/bundle/`
- **Linux**: `src-tauri/target/release/bundle/`

## 项目结构说明

### Rust 后端 (`src-tauri/`)

```
src-tauri/
├── src/
│   ├── main.rs              # Tauri 主入口，包含所有命令
│   ├── db/
│   │   └── mod.rs           # SQLite 数据库操作
│   └── models/
│       └── mod.rs           # 数据模型定义
├── Cargo.toml               # Rust 依赖配置
├── tauri.conf.json          # Tauri 配置
└── icons/                   # 应用图标
```

### Vue3 前端 (`frontend/english-learning-app/`)

```
frontend/english-learning-app/
├── src/
│   ├── views/
│   │   ├── TreeSpace.vue    # 知识树主界面
│   │   ├── StudyList.vue    # 学习记录
│   │   └── TemplateList.vue # 计划模板
│   ├── api/
│   │   └── localAdapter.ts  # Tauri API 适配器
│   ├── router/
│   │   └── index.ts         # 路由配置
│   ├── App.vue              # 应用根组件
│   └── main.ts              # 前端入口
├── package.json             # Node.js 依赖
└── vite.config.ts           # Vite 配置
```

## 开发指南

### 前端开发

```bash
cd frontend/english-learning-app
npm run dev        # 启动 Vite 开发服务器
npm run build      # 构建生产版本
```

### 后端开发

```bash
# 在 src-tauri/src/ 目录下修改 Rust 代码
# 主要文件：
# - main.rs: 添加/修改 Tauri 命令
# - db/mod.rs: 数据库操作
# - models/mod.rs: 数据模型
```

### 数据库

SQLite 数据库文件位置：
- **Windows**: `%APPDATA%/com.histudy.app/histudy.db`
- **macOS**: `~/Library/Application Support/com.histudy.app/histudy.db`
- **Linux**: `~/.local/share/com.histudy.app/histudy.db`

数据表结构：
```sql
-- 计划模板表
CREATE TABLE plans (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    task_type TEXT,
    target INTEGER,
    reward INTEGER,
    disabled BOOLEAN DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 学习记录表
CREATE TABLE studies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    topic TEXT NOT NULL,
    note TEXT,
    duration INTEGER,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 知识树节点表
CREATE TABLE tree_nodes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    parent_id INTEGER,
    name TEXT NOT NULL,
    node_type TEXT,
    content TEXT,
    highlights TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (parent_id) REFERENCES tree_nodes(id) ON DELETE CASCADE
);
```

## API 适配器说明

前端通过 `localAdapter.ts` 与后端通信：

```typescript
// 检测 Tauri 环境
const isTauri = isTauri();

// 调用 Tauri 命令
const result = await invokeCommand('get_templates_cmd');

// 或使用 API 对象
const templates = await templateApi.getAll();
const newId = await templateApi.create({ name: '新模板' });
```

## 常见问题

### 1. 前端依赖安装失败

```bash
# 清理缓存后重试
rm -rf node_modules package-lock.json
npm cache clean --force
npm install
```

### 2. Rust 编译错误

```bash
# 更新 Rust
cargo update

# 清理构建缓存
cargo clean
```

### 3. Tauri 命令未找到

```bash
# 确保安装了 Tauri CLI
cargo install tauri-cli --version "^1.5"

# 或使用 npx
npx tauri dev
```

### 4. 数据库权限错误

确保应用有权限写入应用数据目录。数据库会在首次运行时自动创建。

## 功能特性

### 知识树 (TreeSpace)
- ✅ 可拖拽的知识树结构
- ✅ 支持添加/删除/编辑节点
- ✅ 节点类型：文件夹、文档、知识点、问题、笔记
- ✅ 内容编辑和高亮标记
- ✅ 拖拽移动节点

### 学习记录 (StudyList)
- ✅ 添加学习记录（主题、时长、笔记）
- ✅ 按时间线展示
- ✅ 统计信息（总记录数、总时长、今日记录）
- ✅ 删除记录

### 计划模板 (TemplateList)
- ✅ 创建学习计划模板
- ✅ 设置任务类型、目标值、奖励
- ✅ 启用/禁用模板
- ✅ 编辑和删除模板

## 类型安全

项目使用 TypeScript 严格模式，所有 API 都有完整的类型定义：

```typescript
// 数据模型
interface PlanTemplate {
  id?: number;
  name: string;
  description?: string;
  task_type?: string;
  target?: number;
  reward?: number;
  disabled: boolean;
}

interface Study {
  id?: number;
  topic: string;
  note?: string;
  duration?: number;
  created_at?: string;
}

interface TreeNode {
  id?: number;
  parent_id?: number;
  name: string;
  node_type?: string;
  content?: string;
  highlights?: string;
}
```

## 调试技巧

### 查看日志

Rust 端日志会输出到控制台：
```rust
println!("[Debug] 调试信息");
eprintln!("[Error] 错误信息");
```

前端日志：
```typescript
console.log('[Debug]', data);
```

### 打开开发者工具

在开发模式下，按 `F12` 或 `Ctrl+Shift+I` 打开 Chrome DevTools。

## 许可证

MIT License
