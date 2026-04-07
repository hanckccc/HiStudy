#!/bin/bash

# 打卡学习节节高 - 开发启动脚本

echo "🚀 启动打卡学习节节高开发环境..."
echo ""

# 检查 Node.js
if ! command -v node &> /dev/null; then
    echo "❌ 错误: 未找到 Node.js，请先安装 Node.js 18+"
    exit 1
fi

# 检查 Rust
if ! command -v cargo &> /dev/null; then
    echo "❌ 错误: 未找到 Rust，请先安装 Rust"
    exit 1
fi

# 进入项目目录
cd "$(dirname "$0")"

# 安装前端依赖（如果尚未安装）
if [ ! -d "frontend/english-learning-app/node_modules" ]; then
    echo "📦 安装前端依赖..."
    cd frontend/english-learning-app
    npm install
    if [ $? -ne 0 ]; then
        echo "❌ 前端依赖安装失败"
        exit 1
    fi
    cd ../..
fi

# 安装 Tauri CLI（如果尚未安装）
if ! command -v cargo-tauri &> /dev/null; then
    echo "📦 安装 Tauri CLI..."
    cargo install tauri-cli
fi

echo "🎯 启动 Tauri 开发服务器..."
echo ""

# 启动开发服务器
cargo tauri dev
