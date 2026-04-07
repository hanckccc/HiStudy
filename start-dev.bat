@echo off
chcp 65001 >nul

:: 打卡学习节节高 - 开发启动脚本 (Windows)

echo 🚀 启动打卡学习节节高开发环境...
echo.

:: 检查 Node.js
node --version >nul 2>&1
if errorlevel 1 (
    echo ❌ 错误: 未找到 Node.js，请先安装 Node.js 18+
    pause
    exit /b 1
)

:: 检查 Rust
cargo --version >nul 2>&1
if errorlevel 1 (
    echo ❌ 错误: 未找到 Rust，请先安装 Rust
    pause
    exit /b 1
)

:: 进入项目目录
cd /d "%~dp0"

:: 安装前端依赖（如果尚未安装）
if not exist "frontend\english-learning-app\node_modules" (
    echo 📦 安装前端依赖...
    cd frontend\english-learning-app
    call npm install
    if errorlevel 1 (
        echo ❌ 前端依赖安装失败
        pause
        exit /b 1
    )
    cd ..\..
)

:: 安装 Tauri CLI（如果尚未安装）
cargo tauri --version >nul 2>&1
if errorlevel 1 (
    echo 📦 安装 Tauri CLI...
    cargo install tauri-cli
)

echo 🎯 启动 Tauri 开发服务器...
echo.

:: 启动开发服务器
cargo tauri dev

pause
