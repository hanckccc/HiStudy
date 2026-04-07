# 打卡学习节节高 - 功能说明

## 已完成功能

### 1. 知识树管理

#### 树节点类型
- **📁 文件夹**: 用于组织学习内容
- **📋 学习计划**: 可设置学习目标、时长、奖励积分
- **📝 笔记**: 支持富文本编辑和重难点标记

#### 树操作
- 创建/编辑/删除节点
- 拖拽移动节点
- 展开/折叠文件夹
- 节点搜索和筛选

### 2. 计时器功能

- 为学习计划设置倒计时
- 支持暂停、重置、完成操作
- 学习完成后自动记录学习时长
- 进度条显示学习进度

### 3. 重难点标记

#### 标记类型
- 🟡 **基础** - 黄色标记
- 🟢 **进阶** - 绿色标记
- 🔴 **难点** - 红色标记
- 🔵 **自定义** - 蓝色标记

#### 标记功能
- 选中文本即可标记
- 支持删除标记
- 统计各类型标记数量
- 保存标记到数据库

### 4. 挖空练习生成

- 根据重难点自动生成挖空练习
- 支持导出为 **PDF** 或 **Word** 格式
- 包含参考答案
- 可自定义练习标题

### 5. 历史时间轴/里程碑

#### 里程碑系统
- 📚 **初识笔记** - 创建第一篇笔记
- 📚 **笔记达人** - 创建 10 篇笔记
- 📋 **计划开始** - 创建第一个计划
- 🎯 **计划专家** - 创建 5 个计划
- 🔥 **坚持一周** - 连续学习 7 天
- 🌟 **坚持一月** - 连续学习 30 天

#### 时间轴
- 按日期展示学习记录
- 显示笔记和计划创建时间
- 支持查看详情
- 统计学习天数、笔记数、计划数

### 6. 导入功能

支持导入以下格式：
- **.txt** - 纯文本文件
- **.md** - Markdown 文件
- **.docx** - Word 文档

### 7. 导出功能

支持导出为以下格式：
- **.md** - Markdown 格式（含重难点标记）
- **.txt** - 纯文本格式
- **.docx** - Word 文档
- **.pdf** - PDF 文档

## 项目结构

```
HiStudyProject/
├── src-tauri/                    # Rust 后端
│   ├── src/
│   │   ├── main.rs               # 主入口 + Tauri 命令
│   │   ├── db/mod.rs             # 数据库操作
│   │   ├── models/mod.rs         # 数据模型
│   │   └── document.rs           # 文档生成/解析
│   └── Cargo.toml
│
├── frontend/english-learning-app/ # Vue3 前端
│   ├── src/
│   │   ├── views/
│   │   │   └── TreeSpace.vue     # 主界面
│   │   ├── components/tree/
│   │   │   ├── TreeSidebar.vue   # 左侧树形导航
│   │   │   ├── TreeNode.vue      # 树节点组件
│   │   │   ├── ContentPreview.vue # 内容预览
│   │   │   ├── HighlightPanel.vue # 划重点面板
│   │   │   ├── StudyTimer.vue    # 计时器
│   │   │   └── StudyTimeline.vue # 学习历程
│   │   ├── stores/
│   │   │   └── treeStore.ts      # Pinia Store
│   │   ├── api/
│   │   │   ├── tree.ts           # 树节点 API
│   │   │   ├── plan.ts           # 计划 API
│   │   │   ├── study.ts          # 学习记录 API
│   │   │   └── document.ts       # 文档处理 API
│   │   └── main.ts
│   └── package.json
│
└── README.md
```

## 技术栈

### 后端
- **Tauri**: 1.5 - 桌面应用框架
- **Rust**: 1.70+ - 系统编程语言
- **SQLite**: 本地数据存储
- **docx-rs**: Word 文档处理
- **printpdf**: PDF 文档生成

### 前端
- **Vue 3**: 前端框架
- **TypeScript**: 类型安全
- **Element Plus**: UI 组件库
- **Pinia**: 状态管理
- **Vite**: 构建工具

## 运行方式

```bash
# 进入项目目录
cd HiStudyProject

# 安装前端依赖
cd frontend/english-learning-app
npm install
cd ../..

# 运行开发服务器
cargo tauri dev

# 构建生产版本
cargo tauri build
```

## 数据库表结构

### plans 表 - 计划模板
```sql
CREATE TABLE plans (
    id INTEGER PRIMARY KEY,
    plan_name TEXT NOT NULL,
    task_type TEXT NOT NULL,
    plan_frequency TEXT NOT NULL,
    target_value INTEGER DEFAULT 30,
    reward_points INTEGER DEFAULT 10,
    penalty_points INTEGER DEFAULT 0,
    description TEXT,
    disabled BOOLEAN DEFAULT 0,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
```

### studies 表 - 学习记录
```sql
CREATE TABLE studies (
    id INTEGER PRIMARY KEY,
    plan_id INTEGER,
    topic TEXT NOT NULL,
    duration INTEGER NOT NULL,
    note TEXT,
    created_at TIMESTAMP
);
```

### tree_nodes 表 - 知识树节点
```sql
CREATE TABLE tree_nodes (
    id INTEGER PRIMARY KEY,
    parent_id INTEGER,
    name TEXT NOT NULL,
    node_type TEXT NOT NULL, -- folder/template/note
    content TEXT,
    highlights TEXT, -- JSON
    business_data TEXT, -- JSON
    ref_id INTEGER, -- 关联的计划ID
    collapsed BOOLEAN DEFAULT 0,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
```
