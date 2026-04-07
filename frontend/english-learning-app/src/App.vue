<!-- src/App.vue - 添加 RAG 知识检索菜单 -->
<template>
  <div class="app-container" :style="appStyle">
    <el-aside class="sidebar" :width="isCollapsed ? '64px' : '200px'">
      <div class="logo">
        <span class="logo-icon">🎯</span>
        <span class="logo-text" v-show="!isCollapsed">打卡学习</span>
      </div>

      <el-menu
          :default-active="$route.path"
          router
          class="nav-menu"
          :collapse="isCollapsed"
          :collapse-transition="false"
          background-color="#304156"
          text-color="#bfcbd9"
          active-text-color="#409EFF"
      >
        <!-- 数据仪表盘 -->
        <el-menu-item index="/">
          <el-icon><DataLine /></el-icon>
          <span>数据仪表盘</span>
        </el-menu-item>

        <!-- 知识树 -->
        <el-menu-item index="/treespace">
          <el-icon><Connection /></el-icon>
          <span>知识树</span>
        </el-menu-item>

        <!-- ==================== 新增：RAG 智能知识检索 ==================== -->
        <el-menu-item index="/rag">
          <el-icon><Search /></el-icon>
          <span>知识检索</span>
        </el-menu-item>

        <!-- 番茄钟 -->
        <el-menu-item index="/pomodoro">
          <el-icon><Timer /></el-icon>
          <span>番茄钟</span>
        </el-menu-item>
      </el-menu>

      <div class="sidebar-footer">
        <div class="footer-item" @click="toggleCollapse">
          <el-icon><Fold v-if="!isCollapsed" /><Expand v-else /></el-icon>
          <span v-show="!isCollapsed">{{ isTauriEnv ? '~' : '折叠' }}</span>
        </div>
        <div class="footer-item settings-btn" @click="showSettings = true">
          <el-icon><Setting /></el-icon>
          <span v-show="!isCollapsed">设置</span>
        </div>
      </div>
    </el-aside>

    <el-container class="main-container">
      <el-header class="header" height="50px">
        <div class="header-left">
          <el-breadcrumb>
            <el-breadcrumb-item :to="{ path: '/' }">首页</el-breadcrumb-item>
            <el-breadcrumb-item>{{ $route.meta.title }}</el-breadcrumb-item>
          </el-breadcrumb>
        </div>
      </el-header>

      <el-main class="main-content">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </el-main>
    </el-container>

    <!-- 设置面板 -->
    <SettingsPanel v-model:visible="showSettings" />
  </div>

  <!-- 全局番茄钟悬浮窗 -->
  <PomodoroGlobalTimer ref="globalTimerRef" />
</template>

<script setup lang="ts">
import { ref, computed, provide } from 'vue';
import {
  Connection,
  Fold,
  Expand,
  Setting,
  Timer,
  DataLine,
  Search  // 新增：搜索图标
} from '@element-plus/icons-vue';
import SettingsPanel from '@/components/settings/SettingsPanel.vue';
import { useSettingsStore } from '@/stores/settingsStore';
import PomodoroGlobalTimer from '@/components/pomodoro/PomodoroGlobalTimer.vue';
import type {PomodoroConfig, PomodoroTimerState} from '@/api/types';

const isTauriEnv = ref(false);
const isCollapsed = ref(false);
const showSettings = ref(false);
const settingsStore = useSettingsStore();
const globalTimerRef = ref<InstanceType<typeof PomodoroGlobalTimer>>();

const toggleCollapse = () => {
  isCollapsed.value = !isCollapsed.value;
  settingsStore.setSidebarCollapsed(isCollapsed.value);
};

const appStyle = computed(() => ({
  '--app-scale': settingsStore.uiScale,
  fontSize: `${14 * settingsStore.uiScale}px`,
}));

// 提供给子组件使用
provide('globalTimer', {
  start: (config: PomodoroConfig) => {
    console.log('[App] Starting pomodoro:', config.name);
    return globalTimerRef.value?.startTimer(config, true);
  },
  hasActive: (configId: number) => {
    const timers = globalTimerRef.value?.activeTimers;
    if (!timers) return false;
    return timers.some((t: any) => t.configId === configId && t.status !== 'completed');
  },
  getState: (configId: number): PomodoroTimerState | null => {
    const timer = globalTimerRef.value?.getTimerState?.(configId);
    if (!timer) return null;

    return {
      configId: timer.configId,
      status: timer.status,
      remainingSeconds: timer.remaining,
      totalSeconds: timer.total,
      phase: timer.phase,
      completedFocusCount: timer.completedFocusCount,
      shortBreakDuration: settingsStore.shortBreakSeconds,
      longBreakDuration: settingsStore.longBreakSeconds,
      focusCountBeforeLongBreak: settingsStore.pomodoroLongBreakInterval,
      currentPhaseDuration: timer.total,
    } as unknown as PomodoroTimerState;
  },
  pause: (configId: number) => globalTimerRef.value?.pauseTimer(configId),
  resume: (configId: number) => globalTimerRef.value?.resumeTimer(configId),
  stop: (configId: number) => globalTimerRef.value?.stopTimer(configId),
  getActiveTimers: () => globalTimerRef.value?.activeTimers || []
});
</script>

<style scoped>
.app-container {
  display: flex;
  height: 100vh;
  width: 100vw;
  overflow: hidden;
  font-size: 14px;
}

.sidebar {
  background-color: #304156;
  display: flex;
  flex-direction: column;
  transition: width 0.3s ease;
}

.logo {
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: #2b3a4d;
  border-bottom: 1px solid #1f2d3d;
  overflow: hidden;
}

.logo-icon {
  font-size: 28px;
  margin-right: 8px;
  flex-shrink: 0;
}

.logo-text {
  color: #fff;
  font-size: 16px;
  font-weight: bold;
  white-space: nowrap;
}

.nav-menu {
  flex: 1;
  border-right: none;
}

.pomodoro-badge :deep(.el-badge__content) {
  font-size: 10px;
  padding: 0 4px;
  height: 16px;
  line-height: 16px;
  background-color: #f56c6c;
}

.sidebar-footer {
  padding: 16px;
  border-top: 1px solid #1f2d3d;
}

.footer-item {
  display: flex;
  align-items: center;
  color: #909399;
  font-size: 12px;
  cursor: pointer;
  padding: 8px;
  border-radius: 4px;
  transition: all 0.3s;
  margin-bottom: 4px;
}

.footer-item:hover {
  background: rgba(255,255,255,0.1);
  color: #fff;
}

.footer-item .el-icon {
  margin-right: 8px;
  font-size: 16px;
}

.settings-btn {
  color: #bfcbd9;
}

.main-container {
  flex: 1;
  display: flex;
  flex-direction: column;
  background-color: #f0f2f5;
  min-width: 0;
}

.header {
  background-color: #fff;
  box-shadow: 0 1px 4px rgba(0, 21, 41, 0.08);
  display: flex;
  align-items: center;
  padding: 0 20px;
  z-index: 1;
  flex-shrink: 0;
}

.header-left {
  display: flex;
  align-items: center;
}

.main-content {
  flex: 1;
  padding: 0;
  overflow: auto;
  min-height: 0;
}

.fade-enter-active, .fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from, .fade-leave-to {
  opacity: 0;
}

/* 全局样式 */
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

@media (max-width: 1400px) {
  .app-container { font-size: 13px; }
}

@media (max-width: 1200px) {
  .app-container { font-size: 12px; }
}
</style>