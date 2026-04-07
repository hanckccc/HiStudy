<!-- src/components/rag/SmartSearchBar.vue -->
<template>
  <div class="smart-search-bar" :class="{ 'is-focused': isFocused, 'is-loading': loading }">
    <div class="search-input-wrapper">
      <el-icon class="search-icon"><Search /></el-icon>

      <input
          ref="inputRef"
          v-model="searchQuery"
          type="text"
          class="search-input"
          :placeholder="placeholder"
          @focus="isFocused = true"
          @blur="handleBlur"
          @keydown.enter="handleSearch"
          @keydown.esc="closeSuggestions"
      />

      <div class="input-actions">
        <button
            v-if="searchQuery"
            class="clear-btn"
            @click="clearSearch"
        >
          <el-icon><CircleClose /></el-icon>
        </button>

        <button
            class="search-btn"
            :disabled="!searchQuery.trim() || loading"
            @click="handleSearch"
        >
          <el-icon v-if="loading" class="loading"><Loading /></el-icon>
          <el-icon v-else><ArrowRight /></el-icon>
        </button>
      </div>
    </div>

    <!-- 搜索建议下拉 -->
    <transition name="dropdown">
      <div v-if="showSuggestions && suggestions.length > 0" class="suggestions-dropdown">
        <div class="suggestions-header">搜索历史</div>
        <div
            v-for="(item, index) in suggestions"
            :key="index"
            class="suggestion-item"
            @click="selectSuggestion(item)"
        >
          <el-icon><Clock /></el-icon>
          <span class="suggestion-text">{{ item }}</span>
          <el-icon class="arrow-icon"><ArrowRight /></el-icon>
        </div>
      </div>
    </transition>

    <!-- 快捷提示 -->
    <div v-if="isFocused && !searchQuery" class="search-tips">
      <span class="tip">按 Enter 搜索</span>
      <span class="divider">|</span>
      <span class="tip">支持自然语言提问</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue';
import { Search, ArrowRight, CircleClose, Loading, Clock } from '@element-plus/icons-vue';

const props = defineProps<{
  initialQuery?: string;
  placeholder?: string;
  loading?: boolean;
}>();

const emit = defineEmits<{
  search: [query: string];
  'update:query': [query: string];
}>();

const inputRef = ref<HTMLInputElement>();
const searchQuery = ref(props.initialQuery || '');
const isFocused = ref(false);
const showSuggestions = ref(false);

// 从 localStorage 读取搜索历史
const suggestions = ref<string[]>([]);

onMounted(() => {
  const history = localStorage.getItem('rag_search_history');
  if (history) {
    suggestions.value = JSON.parse(history).slice(0, 5);
  }
});

watch(() => props.initialQuery, (val) => {
  if (val !== undefined) {
    searchQuery.value = val;
  }
});

const handleSearch = () => {
  const query = searchQuery.value.trim();
  if (!query || props.loading) return;

  // 保存搜索历史
  saveToHistory(query);

  emit('search', query);
  showSuggestions.value = false;
};

const saveToHistory = (query: string) => {
  const history = JSON.parse(localStorage.getItem('rag_search_history') || '[]');
  const newHistory = [query, ...history.filter((h: string) => h !== query)].slice(0, 10);
  localStorage.setItem('rag_search_history', JSON.stringify(newHistory));
  suggestions.value = newHistory.slice(0, 5);
};

const clearSearch = () => {
  searchQuery.value = '';
  inputRef.value?.focus();
};

const selectSuggestion = (item: string) => {
  searchQuery.value = item;
  handleSearch();
};

const closeSuggestions = () => {
  showSuggestions.value = false;
};

const handleBlur = () => {
  setTimeout(() => {
    isFocused.value = false;
    showSuggestions.value = false;
  }, 200);
};
</script>

<style scoped>
.smart-search-bar {
  position: relative;
  width: 100%;
}

.search-input-wrapper {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  background: white;
  border: 2px solid #e2e8f0;
  border-radius: 16px;
  transition: all 0.3s;
}

.smart-search-bar.is-focused .search-input-wrapper {
  border-color: #667eea;
  box-shadow: 0 0 0 4px rgba(102, 126, 234, 0.1);
}

.search-icon {
  font-size: 20px;
  color: #94a3b8;
  flex-shrink: 0;
}

.search-input {
  flex: 1;
  border: none;
  outline: none;
  font-size: 15px;
  color: #1e293b;
  background: transparent;
}

.search-input::placeholder {
  color: #94a3b8;
}

.input-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.clear-btn,
.search-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  border-radius: 10px;
  background: transparent;
  color: #64748b;
  cursor: pointer;
  transition: all 0.2s;
}

.clear-btn:hover {
  background: #f1f5f9;
  color: #475569;
}

.search-btn {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
}

.search-btn:hover:not(:disabled) {
  transform: scale(1.05);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
}

.search-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.loading {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

/* 搜索建议下拉 */
.suggestions-dropdown {
  position: absolute;
  top: calc(100% + 8px);
  left: 0;
  right: 0;
  background: white;
  border-radius: 12px;
  box-shadow: 0 8px 32px rgba(0,0,0,0.12);
  z-index: 100;
  overflow: hidden;
}

.suggestions-header {
  padding: 12px 16px;
  font-size: 12px;
  color: #94a3b8;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  border-bottom: 1px solid #f1f5f9;
}

.suggestion-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  cursor: pointer;
  transition: all 0.2s;
}

.suggestion-item:hover {
  background: #f8fafc;
}

.suggestion-text {
  flex: 1;
  font-size: 14px;
  color: #334155;
}

.arrow-icon {
  font-size: 14px;
  color: #94a3b8;
  opacity: 0;
  transition: all 0.2s;
}

.suggestion-item:hover .arrow-icon {
  opacity: 1;
  transform: translateX(4px);
}

/* 快捷提示 */
.search-tips {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
  margin-top: 12px;
  font-size: 12px;
  color: #94a3b8;
}

.divider {
  opacity: 0.5;
}

/* 动画 */
.dropdown-enter-active,
.dropdown-leave-active {
  transition: all 0.2s;
}

.dropdown-enter-from,
.dropdown-leave-to {
  opacity: 0;
  transform: translateY(-8px);
}
</style>