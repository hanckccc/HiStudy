<!-- src/components/settings/SettingsPanel.vue -->
<template>
  <el-drawer
      v-model="visible"
      title="⚙️ 系统设置"
      size="420px"
      :with-header="true"
      class="settings-drawer"
  >
    <div class="settings-content">
      <!-- 界面设置 -->
      <div class="settings-section">
        <h3 class="section-title">
          <el-icon><Monitor /></el-icon>
          界面设置
        </h3>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">界面缩放</span>
            <span class="setting-desc">调整整个界面的显示大小</span>
          </div>
          <div class="setting-control">
            <el-slider
                v-model="settings.uiScale"
                :min="0.8"
                :max="1.2"
                :step="0.05"
                :format-tooltip="(val: number) => `${Math.round(val * 100)}%`"
                @change="saveSettings"
            />
            <span class="scale-value">{{ Math.round(settings.uiScale * 100) }}%</span>
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">左侧栏默认折叠</span>
            <span class="setting-desc">启动时自动折叠左侧边栏</span>
          </div>
          <div class="setting-control">
            <el-switch
                v-model="settings.sidebarCollapsed"
                @change="saveSettings"
            />
          </div>
        </div>
      </div>

      <!-- 显示设置 -->
      <div class="settings-section">
        <h3 class="section-title">
          <el-icon><View /></el-icon>
          显示设置
        </h3>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">护眼模式</span>
            <span class="setting-desc">使用暖色调减少眼睛疲劳</span>
          </div>
          <div class="setting-control">
            <el-switch
                v-model="settings.eyeCareMode"
                @change="saveSettings"
            />
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">默认阅读模式</span>
            <span class="setting-desc">打开笔记时的默认视图</span>
          </div>
          <div class="setting-control">
            <el-select
                v-model="settings.defaultViewMode"
                size="small"
                style="width: 120px"
                @change="saveSettings"
            >
              <el-option label="阅读模式" value="read" />
              <el-option label="编辑模式" value="edit" />
              <el-option label="挖空模式" value="cloze" />
            </el-select>
          </div>
        </div>
      </div>

      <!-- 学习设置 -->
      <div class="settings-section">
        <h3 class="section-title">
          <el-icon><Timer /></el-icon>
          学习设置
        </h3>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">默认学习时长</span>
            <span class="setting-desc">计时器的默认时间（分钟）</span>
          </div>
          <div class="setting-control">
            <el-input-number
                v-model="settings.defaultStudyDuration"
                :min="5"
                :max="180"
                :step="5"
                size="small"
                @change="saveSettings"
            />
          </div>
        </div>

        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">自动保存</span>
            <span class="setting-desc">编辑时自动保存笔记内容</span>
          </div>
          <div class="setting-control">
            <el-switch
                v-model="settings.autoSave"
                @change="saveSettings"
            />
          </div>
        </div>
      </div>
      <!-- 番茄钟设置 -->
      <div class="settings-section">
        <h3 class="section-title">
          <el-icon><Clock /></el-icon>
          番茄钟设置
        </h3>

        <!-- 休息模式选择 -->
        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">休息模式</span>
            <span class="setting-desc">专注完成后的行为</span>
          </div>
          <div class="setting-control">
            <el-radio-group
                v-model="settings.pomodoroRestMode"
                @change="saveSettings"
                size="small"
            >
              <el-radio-button label="silent">静默模式</el-radio-button>
              <el-radio-button label="prompt">提示模式</el-radio-button>
            </el-radio-group>
          </div>
        </div>

        <!-- 弹幕休息提示（仅在提示模式时显示） -->
        <div class="setting-item" v-if="settings.pomodoroRestMode === 'prompt'">
          <div class="setting-info">
            <span class="setting-label">弹幕休息提示</span>
            <span class="setting-desc">专注界面显示滚动休息建议</span>
          </div>
          <div class="setting-control">
            <el-switch
                v-model="settings.pomodoroDanmakuEnabled"
                @change="saveSettings"
            />
          </div>
        </div>

        <!-- 短休息时长 -->
        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">短休息时长</span>
            <span class="setting-desc">专注间的休息时间（分钟）</span>
          </div>
          <div class="setting-control">
            <el-input-number
                v-model="settings.pomodoroShortBreakDuration"
                :min="1"
                :max="30"
                :step="1"
                size="small"
                @change="saveSettings"
            />
          </div>
        </div>

        <!-- 长休息时长 -->
        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">长休息时长</span>
            <span class="setting-desc">多个专注后的长休息（分钟）</span>
          </div>
          <div class="setting-control">
            <el-input-number
                v-model="settings.pomodoroLongBreakDuration"
                :min="5"
                :max="60"
                :step="5"
                size="small"
                @change="saveSettings"
            />
          </div>
        </div>

        <!-- 长休息间隔 -->
        <div class="setting-item">
          <div class="setting-info">
            <span class="setting-label">长休息间隔</span>
            <span class="setting-desc">几个专注后开始长休息</span>
          </div>
          <div class="setting-control">
            <el-input-number
                v-model="settings.pomodoroLongBreakInterval"
                :min="2"
                :max="10"
                :step="1"
                size="small"
                @change="saveSettings"
            />
            <span class="unit">个</span>
          </div>
        </div>
      </div>
      <!-- 数据管理 -->
      <div class="settings-section">
        <h3 class="section-title">
          <el-icon><DataLine /></el-icon>
          数据管理
        </h3>

        <div class="setting-item action-item">
          <div class="setting-info">
            <span class="setting-label">导出所有数据</span>
            <span class="setting-desc">将笔记和设置导出为 JSON 文件</span>
          </div>
          <div class="setting-control">
            <el-button type="primary" size="small" @click="exportData">
              <el-icon><Download /></el-icon>
              导出
            </el-button>
          </div>
        </div>

        <div class="setting-item action-item">
          <div class="setting-info">
            <span class="setting-label">导入数据</span>
            <span class="setting-desc">从 JSON 文件恢复数据</span>
          </div>
          <div class="setting-control">
            <el-upload
                action="#"
                :auto-upload="false"
                :show-file-list="false"
                :on-change="handleImport"
                accept=".json"
            >
              <el-button type="primary" size="small">
                <el-icon><Upload /></el-icon>
                导入
              </el-button>
            </el-upload>
          </div>
        </div>

        <div class="setting-item action-item danger">
          <div class="setting-info">
            <span class="setting-label">重置所有设置</span>
            <span class="setting-desc">恢复到默认配置</span>
          </div>
          <div class="setting-control">
            <el-button type="danger" size="small" plain @click="resetSettings">
              <el-icon><RefreshLeft /></el-icon>
              重置
            </el-button>
          </div>
        </div>
      </div>

      <!-- 关于 -->
      <div class="settings-section about-section">
        <div class="about-content">
          <div class="about-logo">🎯</div>
          <h4>打卡学习</h4>
          <p>版本 1.0.0</p>
          <p class="about-desc">高效学习，从这里开始</p>
        </div>
      </div>
    </div>
  </el-drawer>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from 'vue';
import { Monitor, View, Timer, DataLine, Download, Upload, RefreshLeft, Clock } from '@element-plus/icons-vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { useSettingsStore } from '@/stores/settingsStore';

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  'update:visible': [value: boolean];
}>();

const settingsStore = useSettingsStore();

const visible = ref(props.visible);
const settings = ref({ ...settingsStore.$state });

// 同步外部 visible 变化
watch(() => props.visible, (val) => {
  visible.value = val;
  if (val) {
    settings.value = { ...settingsStore.$state };
  }
});

watch(visible, (val) => {
  emit('update:visible', val);
});

function saveSettings() {
  settingsStore.$patch(settings.value);
  ElMessage.success('设置已保存');
}

function exportData() {
  const data = settingsStore.exportSettings();
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `study-settings-${new Date().toISOString().split('T')[0]}.json`;
  a.click();
  URL.revokeObjectURL(url);
  ElMessage.success('设置已导出');
}

function handleImport(file: any) {
  const reader = new FileReader();
  reader.onload = (e) => {
    try {
      const data = JSON.parse(e.target?.result as string);
      settingsStore.importSettings(data);
      settings.value = { ...settingsStore.$state };
      ElMessage.success('设置已导入');
    } catch (err) {
      ElMessage.error('导入失败：文件格式错误');
    }
  };
  reader.readAsText(file.raw);
}

async function resetSettings() {
  try {
    await ElMessageBox.confirm(
        '确定要重置所有设置吗？此操作不可恢复。',
        '确认重置',
        {
          confirmButtonText: '确定',
          cancelButtonText: '取消',
          type: 'warning',
        }
    );
    settingsStore.resetSettings();
    settings.value = { ...settingsStore.$state };
    ElMessage.success('设置已重置');
  } catch {
    // 用户取消
  }
}
</script>

<style scoped>
.settings-drawer :deep(.el-drawer__header) {
  margin-bottom: 0;
  padding: 20px;
  border-bottom: 1px solid #e2e8f0;
}

.settings-drawer :deep(.el-drawer__title) {
  font-size: 18px;
  font-weight: 600;
  color: #1e293b;
}

.settings-content {
  padding: 20px;
}

.settings-section {
  margin-bottom: 32px;
}

.section-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  font-weight: 600;
  color: #64748b;
  margin: 0 0 16px 0;
  padding-bottom: 8px;
  border-bottom: 1px solid #e2e8f0;
}

.section-title .el-icon {
  font-size: 16px;
}

.setting-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 0;
  border-bottom: 1px solid #f1f5f9;
}

.setting-item:last-child {
  border-bottom: none;
}

.setting-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  margin-right: 16px;
}

.setting-label {
  font-size: 14px;
  font-weight: 500;
  color: #334155;
}

.setting-desc {
  font-size: 12px;
  color: #94a3b8;
}

.setting-control {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
}

.scale-value, .unit {
  font-size: 13px;
  color: #64748b;
  min-width: 40px;
  text-align: right;
}

.unit {
  min-width: 30px;
}

.action-item {
  padding: 12px 0;
}

.action-item.danger .setting-label {
  color: #ef4444;
}

/* 关于部分 */
.about-section {
  margin-top: 40px;
  padding-top: 24px;
  border-top: 1px solid #e2e8f0;
}

.about-content {
  text-align: center;
  color: #64748b;
}

.about-logo {
  font-size: 48px;
  margin-bottom: 12px;
}

.about-content h4 {
  margin: 0 0 4px 0;
  font-size: 16px;
  color: #334155;
}

.about-content p {
  margin: 0;
  font-size: 13px;
}

.about-desc {
  margin-top: 8px !important;
  font-size: 12px;
  color: #94a3b8;
}

/* 滑块样式优化 */
:deep(.el-slider) {
  width: 120px;
}

:deep(.el-slider__runway) {
  height: 4px;
}

:deep(.el-slider__bar) {
  height: 4px;
  background: linear-gradient(90deg, #667eea 0%, #764ba2 100%);
}

:deep(.el-slider__button) {
  width: 14px;
  height: 14px;
  border: 2px solid #667eea;
}
</style>