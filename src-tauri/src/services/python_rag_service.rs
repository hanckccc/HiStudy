// src-tauri/src/services/python_rag_service.rs

use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;
use once_cell::sync::Lazy;
use reqwest::Client;
use serde::{Deserialize, Serialize};

// 全局Python进程管理
static PYTHON_SERVICE: Lazy<Arc<Mutex<Option<Child>>>> =
    Lazy::new(|| Arc::new(Mutex::new(None)));

#[derive(Serialize, Deserialize, Clone, Debug)]  // ← 确保有 Serialize
pub struct IndexNoteRequest {
    pub node_id: i64,
    pub title: String,
    pub content: String,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]  // ← 确保有 Serialize
pub struct SearchRequest {
    pub query: String,
    pub top_k: i32,
    pub filter_node_ids: Option<Vec<i64>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]  // ← 确保有 Serialize
pub struct SearchResponse {
    pub query: String,
    pub results: Vec<SearchResult>,
    pub suggestions: Vec<ClozeSuggestion>,
    pub query_embedding_time_ms: f64,
    pub search_time_ms: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]  // ← 确保有 Serialize
pub struct SearchResult {
    pub chunk_id: String,
    pub node_id: i64,
    pub content: String,
    pub score: f32,
    pub metadata: serde_json::Value,
    pub suggested_color: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ClozeSuggestion {
    pub text: String,
    pub context_before: String,
    pub context_after: String,
    pub relevance_score: f32,
    pub suggested_color: String,
}

pub struct PythonRagManager {
    client: Client,
    base_url: String,
}

impl PythonRagManager {
    pub fn new() -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP客户端创建失败: {}", e))?;

        Ok(Self {
            client,
            base_url: "http://127.0.0.1:8654".to_string(),
        })
    }

    /// 获取Python可执行文件路径
    fn get_python_path() -> Result<String, String> {
        // 优先找项目虚拟环境
        let venv_paths = [
            "python/.venv/bin/python",
            "python/.venv/Scripts/python.exe",
            "python/venv/bin/python",
            "python/venv/Scripts/python.exe",
            ".venv/bin/python",
            ".venv/Scripts/python.exe",
        ];

        for path in &venv_paths {
            if std::path::Path::new(path).exists() {
                return Ok(path.to_string());
            }
        }

        // 找系统Python
        for cmd in &["python3", "python"] {
            if Command::new(cmd).arg("--version").output().is_ok() {
                return Ok(cmd.to_string());
            }
        }

        Err("未找到Python环境。请先运行: cd python && python -m venv .venv && pip install -r requirements.txt".to_string())
    }

    /// 获取rag_server.py路径（相对于项目根目录）
    fn get_script_path() -> Result<String, String> {
        // 开发模式：直接找python目录
        let dev_path = "python/rag_server.py";
        if std::path::Path::new(dev_path).exists() {
            return Ok(dev_path.to_string());
        }

        // 打包模式：在tauri资源目录中
        // 需要在tauri.conf.json中配置 "resources": ["python/"]
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let resource_path = exe_dir.join("../python/rag_server.py");
                if resource_path.exists() {
                    return Ok(resource_path.to_string_lossy().to_string());
                }
            }
        }

        Err("未找到 python/rag_server.py，请确保文件存在".to_string())
    }

    /// 获取ChromaDB存储路径（放在tauri应用数据目录）
    fn get_db_path() -> String {
        // 使用系统应用数据目录
        let app_dir = dirs::data_dir()
            .unwrap_or_else(|| std::env::temp_dir())
            .join("com.yourapp.noteapp")
            .join("chroma_db");

        // 确保目录存在
        let _ = std::fs::create_dir_all(&app_dir);

        app_dir.to_string_lossy().to_string()
    }

    /// 启动Python服务
    pub async fn start_service(&self) -> Result<(), String> {
        // 检查是否已运行
        if self.health_check().await {
            println!("[RAG] Python服务已在运行");
            return Ok(());
        }

        let python_path = Self::get_python_path()?;
        let script_path = Self::get_script_path()?;
        let db_path = Self::get_db_path();

        println!("[RAG] 启动Python服务...");
        println!("[RAG] Python: {}", python_path);
        println!("[RAG] 脚本: {}", script_path);
        println!("[RAG] 数据库: {}", db_path);

        // 检查依赖
        self.check_dependencies(&python_path).await?;

        // 启动子进程
        let child = Command::new(&python_path)
            .arg(&script_path)
            .env("CHROMA_DB_PATH", db_path)
            .env("EMBEDDING_MODEL", "BAAI/bge-small-zh-v1.5")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("启动Python失败: {}", e))?;

        // 保存进程
        *PYTHON_SERVICE.lock().map_err(|e| format!("锁错误: {}", e))? = Some(child);

        // 等待服务就绪
        println!("[RAG] 等待服务就绪...");
        for i in 0..30 {
            sleep(Duration::from_millis(500)).await;
            if self.health_check().await {
                println!("[RAG] 服务已就绪 ({}ms)", (i+1)*500);
                return Ok(());
            }
        }

        Err("Python服务启动超时，请检查python/rag_server.py是否能正常运行".to_string())
    }

    /// 检查Python依赖
    async fn check_dependencies(&self, python_path: &str) -> Result<(), String> {
        let check_script = "import fastapi, chromadb, sentence_transformers, langchain; print('OK')";
        let output = Command::new(python_path)
            .args(&["-c", check_script])
            .output()
            .map_err(|e| format!("检查依赖失败: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "Python依赖未安装。\n请运行: cd python && pip install -r requirements.txt\n错误: {}",
                stderr
            ));
        }

        Ok(())
    }

    /// 健康检查
    pub async fn health_check(&self) -> bool {
        match self.client
            .get(format!("{}/health", self.base_url))
            .send()
            .await
        {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }

    /// 停止服务
    pub fn stop_service(&self) -> Result<(), String> {
        let mut lock = PYTHON_SERVICE.lock()
            .map_err(|e| format!("锁错误: {}", e))?;

        if let Some(mut child) = lock.take() {
            // 尝试优雅关闭
            let _ = self.client
                .post(format!("{}/shutdown", self.base_url))
                .send();

            sleep(Duration::from_millis(300));

            // 强制终止
            let _ = child.kill();
            println!("[RAG] Python服务已停止");
        }

        Ok(())
    }

    /// API: 索引笔记
    pub async fn index_note(&self, request: IndexNoteRequest) -> Result<Vec<String>, String> {
        let resp = self.client
            .post(format!("{}/index", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("请求失败: {}", e))?;

        let data: serde_json::Value = resp.json().await
            .map_err(|e| format!("解析失败: {}", e))?;

        if data["success"].as_bool().unwrap_or(false) {
            let ids: Vec<String> = serde_json::from_value(data["chunk_ids"].clone())
                .map_err(|e| format!("解析失败: {}", e))?;
            Ok(ids)
        } else {
            Err(data["detail"].as_str().unwrap_or("未知错误").to_string())
        }
    }

    /// API: 搜索
    pub async fn search(&self, request: SearchRequest) -> Result<SearchResponse, String> {
        let resp = self.client
            .post(format!("{}/search", self.base_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("请求失败: {}", e))?;

        if !resp.status().is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(format!("服务错误: {}", text));
        }

        resp.json().await
            .map_err(|e| format!("解析响应失败: {}", e))
    }

    /// API: 删除笔记索引
    pub async fn delete_node_index(&self, node_id: i64) -> Result<bool, String> {
        let resp = self.client
            .post(format!("{}/delete", self.base_url))
            .json(&serde_json::json!({ "node_id": node_id }))
            .send()
            .await
            .map_err(|e| format!("请求失败: {}", e))?;

        let data: serde_json::Value = resp.json().await
            .map_err(|e| format!("解析失败: {}", e))?;

        Ok(data["success"].as_bool().unwrap_or(false))
    }
}