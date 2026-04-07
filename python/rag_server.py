# ============ 第 1-25 行应该是这样 ============

import asyncio
import json
import os
import re
import signal
import sys
from contextlib import asynccontextmanager
from dataclasses import dataclass
from typing import List, Optional, Dict, Any
from datetime import datetime

import numpy as np
import uvicorn
from fastapi import FastAPI, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel

# 向量数据库
import chromadb
from chromadb.config import Settings

# 嵌入模型 (本地运行，无需API Key)
from sentence_transformers import SentenceTransformer

# 智能分块
from langchain_text_splitters import RecursiveCharacterTextSplitter
# ============ 配置 ============
CHROMA_DB_PATH = os.environ.get("CHROMA_DB_PATH", "./chroma_db")
EMBEDDING_MODEL = os.environ.get("EMBEDDING_MODEL", "BAAI/bge-small-zh-v1.5")  # 中文优化
CHUNK_SIZE = 500
CHUNK_OVERLAP = 100

# ============ 数据模型 ============

class IndexNoteRequest(BaseModel):
    node_id: int
    title: str
    content: str  # HTML格式
    metadata: Optional[Dict[str, Any]] = None

class SearchRequest(BaseModel):
    query: str
    top_k: int = 5
    filter_node_ids: Optional[List[int]] = None

class SearchResult(BaseModel):
    chunk_id: str
    node_id: int
    content: str
    score: float
    metadata: Dict[str, Any]
    suggested_color: str  # yellow/green/red/blue

class ClozeSuggestion(BaseModel):
    text: str
    context_before: str
    context_after: str
    relevance_score: float
    suggested_color: str

class SearchResponse(BaseModel):
    query: str
    results: List[SearchResult]
    suggestions: List[ClozeSuggestion]
    query_embedding_time_ms: float
    search_time_ms: float

class DeleteNodeRequest(BaseModel):
    node_id: int

class HealthResponse(BaseModel):
    status: str
    model: str
    collection_count: int

# ============ RAG核心引擎 ============

class RagEngine:
    def __init__(self):
        self.model: Optional[SentenceTransformer] = None
        self.client: Optional[chromadb.Client] = None
        self.collection: Optional[chromadb.Collection] = None
        self.text_splitter: Optional[RecursiveCharacterTextSplitter] = None

    async def initialize(self):
        """异步初始化模型和数据库"""
        print(f"[RAG] 正在加载嵌入模型: {EMBEDDING_MODEL}")
        self.model = SentenceTransformer(EMBEDDING_MODEL, device="cpu")

        print(f"[RAG] 正在连接ChromaDB: {CHROMA_DB_PATH}")
        self.client = chromadb.PersistentClient(
            path=CHROMA_DB_PATH,
            settings=Settings(anonymized_telemetry=False)
        )

        # 获取或创建集合
        self.collection = self.client.get_or_create_collection(
            name="note_chunks",
            metadata={"hnsw:space": "cosine"}
        )

        # 文本分块器
        self.text_splitter = RecursiveCharacterTextSplitter(
            chunk_size=CHUNK_SIZE,
            chunk_overlap=CHUNK_OVERLAP,
            separators=["\n\n", "\n", "。", "，", " ", ""],
            length_function=len,
        )

        print(f"[RAG] 初始化完成，当前文档块数: {self.collection.count()}")

    def _html_to_text(self, html: str) -> str:
        """简单HTML清理"""
        # 移除HTML标签
        text = re.sub(r'<[^>]+>', '', html)
        # 解码HTML实体
        text = text.replace('&nbsp;', ' ')
        text = text.replace('&lt;', '<')
        text = text.replace('&gt;', '>')
        text = text.replace('&amp;', '&')
        # 规范化空白
        text = re.sub(r'\n\s*\n', '\n\n', text)
        return text.strip()

    def _extract_key_concepts(self, text: str, top_n: int = 3) -> List[str]:
        """提取关键概念作为挖空候选"""
        # 简单实现：提取引号内容、括号内容、专业术语
        concepts = []

        # 引号内容
        quotes = re.findall(r'「([^」]+)」|“([^”]+)”|\'([^\']+)\'', text)
        for match in quotes:
            concept = next((m for m in match if m), None)
            if concept and len(concept) > 2:
                concepts.append(concept)

        # 括号内的解释
        parens = re.findall(r'（([^）]+)）|\(([^)]+)\)', text)
        for match in parens:
            concept = next((m for m in match if m), None)
            if concept and 5 < len(concept) < 50:
                concepts.append(concept)

        # 中文专业术语（连续2-10个中文字符）
        terms = re.findall(r'[\u4e00-\u9fa5]{2,10}(?:技术|方法|算法|模型|系统|原理|概念)', text)
        concepts.extend(terms)

        # 去重并限制数量
        seen = set()
        unique = []
        for c in concepts:
            if c not in seen and len(c) < 100:
                seen.add(c)
                unique.append(c)
                if len(unique) >= top_n:
                    break

        return unique

    def _get_context(self, text: str, target: str, window: int = 30) -> tuple:
        """获取目标文本的上下文"""
        idx = text.find(target)
        if idx == -1:
            return "", ""
        before = text[max(0, idx-window):idx]
        after = text[idx+len(target):min(len(text), idx+len(target)+window)]
        return before, after

    def _suggest_color(self, score: float) -> str:
        """根据相关性分数建议颜色"""
        if score > 0.85:
            return "red"      # 高相关 = 难点
        elif score > 0.7:
            return "yellow"   # 中相关 = 重点
        elif score > 0.5:
            return "blue"     # 低相关 = 疑问
        else:
            return "green"    # 背景知识 = 掌握

    async def index_note(self, request: IndexNoteRequest) -> List[str]:
        """索引笔记到向量库"""
        import time
        start = time.time()

        # 清理HTML
        plain_text = self._html_to_text(request.content)
        if len(plain_text) < 10:
            raise ValueError("内容太短，无法索引")

        # 智能分块
        chunks = self.text_splitter.split_text(plain_text)

        # 生成ID
        chunk_ids = [f"{request.node_id}_{i}" for i in range(len(chunks))]

        # 生成向量
        embeddings = self.model.encode(chunks, convert_to_numpy=True).tolist()

        # 准备元数据
        metadatas = []
        for i, chunk in enumerate(chunks):
            metadatas.append({
                "node_id": request.node_id,
                "title": request.title,
                "chunk_index": i,
                "total_chunks": len(chunks),
                "is_heading": len(chunk) < 100 and not chunk.endswith("。"),
                "timestamp": datetime.now().isoformat(),
                **(request.metadata or {})
            })

        # 入库
        self.collection.add(
            ids=chunk_ids,
            embeddings=embeddings,
            documents=chunks,
            metadatas=metadatas
        )

        elapsed = (time.time() - start) * 1000
        print(f"[RAG] 索引完成: node_id={request.node_id}, chunks={len(chunks)}, time={elapsed:.1f}ms")

        return chunk_ids

    async def search(self, request: SearchRequest) -> SearchResponse:
        """语义检索并生成挖空建议"""
        import time

        # 向量化查询
        t0 = time.time()
        query_embedding = self.model.encode(request.query, convert_to_numpy=True).tolist()
        embed_time = (time.time() - t0) * 1000

        # 构建过滤条件
        where_filter = None
        if request.filter_node_ids:
            where_filter = {"node_id": {"$in": request.filter_node_ids}}

        # 执行检索
        t1 = time.time()
        results = self.collection.query(
            query_embeddings=[query_embedding],
            n_results=request.top_k * 2,  # 多取一些用于过滤
            where=where_filter,
            include=["documents", "metadatas", "distances"]
        )
        search_time = (time.time() - t1) * 1000

        # 处理结果
        search_results = []
        suggestions = []

        if results["ids"] and len(results["ids"][0]) > 0:
            seen_nodes = set()  # 去重

            for i, (chunk_id, content, metadata, distance) in enumerate(zip(
                    results["ids"][0],
                    results["documents"][0],
                    results["metadatas"][0],
                    results["distances"][0]
            )):
                # 余弦距离转相似度
                score = 1 - distance

                # 跳过低质量结果
                if score < 0.3:
                    continue

                node_id = metadata["node_id"]

                # 同一笔记只保留最相关的一段
                if node_id in seen_nodes and len(seen_nodes) >= request.top_k:
                    continue
                seen_nodes.add(node_id)

                # 构建结果
                search_results.append(SearchResult(
                    chunk_id=chunk_id,
                    node_id=node_id,
                    content=content,
                    score=score,
                    metadata=metadata,
                    suggested_color=self._suggest_color(score)
                ))

                # 提取挖空建议（只从高相关结果）
                if score > 0.6:
                    concepts = self._extract_key_concepts(content, top_n=2)
                    for concept in concepts:
                        before, after = self._get_context(content, concept, 25)
                        suggestions.append(ClozeSuggestion(
                            text=concept,
                            context_before=before,
                            context_after=after,
                            relevance_score=score,
                            suggested_color=self._suggest_color(score)
                        ))

                if len(search_results) >= request.top_k:
                    break

        return SearchResponse(
            query=request.query,
            results=search_results,
            suggestions=suggestions[:5],  # 限制建议数量
            query_embedding_time_ms=embed_time,
            search_time_ms=search_time
        )

    async def delete_node(self, request: DeleteNodeRequest) -> bool:
        """删除笔记的所有向量"""
        # ChromaDB 不支持直接按metadata删除，需要查询后删除
        results = self.collection.get(
            where={"node_id": request.node_id}
        )
        if results["ids"]:
            self.collection.delete(ids=results["ids"])
            print(f"[RAG] 删除节点 {request.node_id} 的 {len(results['ids'])} 个文档块")
            return True
        return False

    def get_stats(self) -> Dict[str, Any]:
        """获取统计信息"""
        return {
            "model": EMBEDDING_MODEL,
            "collection_count": self.collection.count() if self.collection else 0,
            "db_path": CHROMA_DB_PATH
        }

# ============ FastAPI 应用 ============

# 全局引擎实例
rag_engine = RagEngine()

@asynccontextmanager
async def lifespan(app: FastAPI):
    """应用生命周期管理"""
    # 启动时初始化
    await rag_engine.initialize()
    yield
    # 关闭时清理
    print("[RAG] 服务关闭")

app = FastAPI(
    title="Personal Note RAG Service",
    description="为Rust Tauri应用提供RAG能力",
    version="1.0.0",
    lifespan=lifespan
)

# CORS (允许Tauri前端调用)
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # 生产环境应限制为tauri://localhost
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

@app.post("/index", response_model=Dict[str, Any])
async def index_note(request: IndexNoteRequest):
    """索引笔记"""
    try:
        chunk_ids = await rag_engine.index_note(request)
        return {
            "success": True,
            "chunk_ids": chunk_ids,
            "count": len(chunk_ids)
        }
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@app.post("/search", response_model=SearchResponse)
async def search(request: SearchRequest):
    """语义检索"""
    try:
        return await rag_engine.search(request)
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@app.post("/delete", response_model=Dict[str, Any])
async def delete_node(request: DeleteNodeRequest):
    """删除笔记索引"""
    try:
        success = await rag_engine.delete_node(request)
        return {"success": success}
    except Exception as e:
        raise HTTPException(status_code=500, detail=str(e))

@app.get("/health", response_model=HealthResponse)
async def health():
    """健康检查"""
    stats = rag_engine.get_stats()
    return HealthResponse(
        status="healthy",
        model=stats["model"],
        collection_count=stats["collection_count"]
    )

@app.post("/shutdown")
async def shutdown():
    """优雅关闭（供Rust调用）"""
    asyncio.create_task(shutdown_server())
    return {"message": "Shutting down..."}

async def shutdown_server():
    """延迟关闭"""
    await asyncio.sleep(0.5)
    os.kill(os.getpid(), signal.SIGTERM)

def signal_handler(sig, frame):
    """信号处理"""
    print("\n[RAG] 收到终止信号，正在关闭...")
    sys.exit(0)

signal.signal(signal.SIGINT, signal_handler)
signal.signal(signal.SIGTERM, signal_handler)

if __name__ == "__main__":
    # 检查依赖
    print("=" * 50)
    print("个人笔记RAG服务启动中...")
    print(f"嵌入模型: {EMBEDDING_MODEL}")
    print(f"向量数据库: {CHROMA_DB_PATH}")
    print("=" * 50)

    uvicorn.run(
        app,
        host="127.0.0.1",
        port=8654,  # 固定端口，Rust端配置
        log_level="info"
    )