<!-- src/components/modes/EditMode.vue -->
<template>
  <div class="edit-mode">
    <!-- 工具栏 -->
    <div v-if="editor" class="editor-toolbar">
      <div class="toolbar-group">
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('bold') }"
            @click="editor.chain().focus().toggleBold().run()"
        >
          <strong>B</strong>
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('italic') }"
            @click="editor.chain().focus().toggleItalic().run()"
        >
          <em>I</em>
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('strike') }"
            @click="editor.chain().focus().toggleStrike().run()"
        >
          <s>S</s>
        </button>
      </div>

      <div class="toolbar-divider"></div>

      <div class="toolbar-group">
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('heading', { level: 1 }) }"
            @click="editor.chain().focus().toggleHeading({ level: 1 }).run()"
        >
          H1
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('heading', { level: 2 }) }"
            @click="editor.chain().focus().toggleHeading({ level: 2 }).run()"
        >
          H2
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('heading', { level: 3 }) }"
            @click="editor.chain().focus().toggleHeading({ level: 3 }).run()"
        >
          H3
        </button>
      </div>

      <div class="toolbar-divider"></div>

      <div class="toolbar-group">
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('bulletList') }"
            @click="editor.chain().focus().toggleBulletList().run()"
        >
          •
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive('orderedList') }"
            @click="editor.chain().focus().toggleOrderedList().run()"
        >
          1.
        </button>
      </div>

      <div class="toolbar-divider"></div>

      <!-- 高亮标记 -->
      <div class="toolbar-group">
        <span class="group-label">标记</span>
        <button
            v-for="color in highlightColors"
            :key="color.value"
            class="toolbar-btn color-btn"
            :class="[color.class, { active: isHighlightActive(color.value) }]"
            @click="toggleHighlight(color.value)"
            :title="color.label"
        >
          <span class="color-dot"></span>
        </button>
        <button
            class="toolbar-btn"
            @click="editor?.chain().focus().unsetHighlight().run()"
            title="清除标记"
        >
          ✕
        </button>
      </div>

      <div class="toolbar-divider"></div>

      <div class="toolbar-group">
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive({ textAlign: 'left' }) }"
            @click="editor.chain().focus().setTextAlign('left').run()"
        >
          ⬅
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive({ textAlign: 'center' }) }"
            @click="editor.chain().focus().setTextAlign('center').run()"
        >
          ↔
        </button>
        <button
            class="toolbar-btn"
            :class="{ active: editor.isActive({ textAlign: 'right' }) }"
            @click="editor.chain().focus().setTextAlign('right').run()"
        >
          ➡
        </button>
      </div>

      <div class="toolbar-divider"></div>

      <div class="toolbar-group">
        <button
            class="toolbar-btn"
            @click="editor.chain().focus().toggleBlockquote().run()"
            :class="{ active: editor.isActive('blockquote') }"
        >
          ❝
        </button>
        <button
            class="toolbar-btn"
            @click="editor.chain().focus().toggleCodeBlock().run()"
            :class="{ active: editor.isActive('codeBlock') }"
        >
          &lt;/&gt;
        </button>
        <button
            class="toolbar-btn"
            @click="editor.chain().focus().setHorizontalRule().run()"
        >
          —
        </button>
        <button
            class="toolbar-btn"
            @click="editor.chain().focus().clearNodes().unsetAllMarks().run()"
        >
          🧹
        </button>
      </div>
    </div>

    <!-- 编辑器 -->
    <div class="editor-wrapper">
      <editor-content :editor="editor" class="editor-content" />
      <div class="editor-stats">
        <span>{{ charCount }} 字</span>
        <span>{{ wordCount }} 词</span>
        <span v-if="highlightCount > 0" class="stat-highlights">📌 {{ highlightCount }} 处标记</span>
      </div>
    </div>

    <!-- 操作按钮 -->
    <div class="edit-actions">
      <button class="btn-secondary" @click="handleCancel">取消</button>
      <button class="btn-primary" @click="handleSave" :disabled="!hasContent">
        保存 ({{ highlightCount }} 处标记)
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onBeforeUnmount } from 'vue';
import { useEditor, EditorContent } from '@tiptap/vue-3';
import StarterKit from '@tiptap/starter-kit';
import Highlight from '@tiptap/extension-highlight';
import TextAlign from '@tiptap/extension-text-align';
import Placeholder from '@tiptap/extension-placeholder';

const props = defineProps<{
  content: string;
}>();

const emit = defineEmits<{
  'save': [data: { content: string; highlights: any[] }];
  'cancel': [];
}>();

const highlightColors = [
  { value: 'yellow', label: '重点', class: 'yellow', hex: '#fbbf24' },
  { value: 'green', label: '掌握', class: 'green', hex: '#34d399' },
  { value: 'red', label: '难点', class: 'red', hex: '#f87171' },
  { value: 'blue', label: '疑问', class: 'blue', hex: '#60a5fa' },
];

const editor = useEditor({
  content: props.content || '<p></p>',
  extensions: [
    StarterKit.configure({ heading: { levels: [1, 2, 3] } }),
    Highlight.configure({ multicolor: true }),
    TextAlign.configure({ types: ['heading', 'paragraph'] }),
    Placeholder.configure({ placeholder: '开始输入笔记内容...' }),
  ],
  editorProps: {
    attributes: { class: 'prose-editor' },
  },
});

const charCount = computed(() => editor.value?.getText().length || 0);
const wordCount = computed(() => {
  if (!editor.value) return 0;
  const text = editor.value.getText();
  const chinese = (text.match(/[\u4e00-\u9fa5]/g) || []).length;
  const english = (text.match(/[a-zA-Z]+/g) || []).length;
  return chinese + english;
});
const hasContent = computed(() => (editor.value?.getText().trim().length || 0) > 0);

const highlightCount = computed(() => {
  if (!editor.value) return 0;
  let count = 0;
  editor.value.state.doc.descendants((node) => {
    if (node.isText && node.marks.some(m => m.type.name === 'highlight')) {
      count++;
    }
  });
  return count;
});

function isHighlightActive(colorValue: string): boolean {
  if (!editor.value) return false;
  const color = highlightColors.find(c => c.value === colorValue)?.hex;
  return color ? editor.value.isActive('highlight', { color }) : false;
}

function toggleHighlight(colorValue: string) {
  if (!editor.value) return;
  const color = highlightColors.find(c => c.value === colorValue)?.hex;
  if (!color) return;

  if (isHighlightActive(colorValue)) {
    editor.value.chain().focus().unsetHighlight().run();
  } else {
    editor.value.chain().focus().setHighlight({ color }).run();
  }
}

// ==================== 关键：提取高亮并生成路径 ====================

function extractHighlights(): any[] {
  if (!editor.value) return [];

  const highlights: any[] = [];
  const doc = editor.value.state.doc;

  // 构建节点索引映射
  const nodeInfo: Array<{
    pos: number;
    text: string;
    parentType: string;
    parentIndex: number;  // 同类型兄弟中的索引
    path: string;
  }> = [];

  // 统计同类型节点数量
  const typeCounter: Map<string, number> = new Map();

  doc.descendants((node, pos, parent, index) => {
    if (!node.isText || !node.text) return;

    const parentType = parent?.type.name || 'doc';

    // 计算父节点在同类型中的索引
    let parentIndex = 0;
    if (parent) {
      const siblings = doc.content.content;
      let count = 0;
      for (let i = 0; i < siblings.length; i++) {
        if (siblings[i].type.name === parentType) {
          count++;
          if (siblings[i] === parent) {
            parentIndex = count;
            break;
          }
        }
      }
    }

    // 构建路径
    const path = buildDomPath(doc, pos, parent, index);

    nodeInfo.push({
      pos,
      text: node.text,
      parentType,
      parentIndex,
      path
    });
  });

  // 统计每个文本的出现次数
  const textOccurrence: Map<string, number> = new Map();

  // 收集高亮
  doc.descendants((node, pos) => {
    if (!node.isText) return;

    node.marks.forEach(mark => {
      if (mark.type.name === 'highlight') {
        const hexColor = mark.attrs.color as string;
        const colorMap: Record<string, string> = {
          '#fbbf24': 'yellow',
          '#34d399': 'green',
          '#f87171': 'red',
          '#60a5fa': 'blue',
        };

        const text = node.text || '';
        const color = colorMap[hexColor] || 'yellow';

        // 找到节点信息
        const info = nodeInfo.find(n => n.pos === pos);

        // 计算这是第几个相同文本
        const currentCount = (textOccurrence.get(text) || 0) + 1;
        textOccurrence.set(text, currentCount);

        // 获取上下文
        const fullText = doc.textContent || '';
        const textPos = fullText.indexOf(text, pos);
        const contextBefore = fullText.slice(Math.max(0, textPos - 20), textPos);
        const contextAfter = fullText.slice(textPos + text.length, textPos + text.length + 20);

        highlights.push({
          text: text,
          color: color,
          path: info?.path,                    // DOM路径: body>h1[1]>text[0]
          parentTag: info?.parentType,          // h1, p, li等
          textIndex: currentCount,               // 第几个相同文本
          contextBefore: contextBefore,          // 前20字符
          contextAfter: contextAfter,            // 后20字符
          contentHash: computeHash(info?.text || text), // 段落哈希
        });
      }
    });
  });

  console.log('提取的高亮:', highlights.map(h => ({ text: h.text, path: h.path, parentTag: h.parentTag })));
  return highlights;
}

/**
 * 构建DOM路径
 */
function buildDomPath(doc: any, pos: number, parent: any, index: number): string {
  const path: string[] = ['body'];

  if (!parent) return path.join('>');

  // 父节点类型
  const parentType = parent.type.name;

  // 计算父节点在同类型中的索引 (1-based)
  let sameTypeIndex = 1;
  const siblings = doc.content?.content || [];

  for (let i = 0; i < siblings.length; i++) {
    if (siblings[i].type.name === parentType) {
      if (siblings[i] === parent) {
        sameTypeIndex = i + 1;
        break;
      }
    }
  }

  path.push(`${parentType}[${sameTypeIndex}]`);

  // 文本节点索引
  if (parent.content) {
    const textNodes = parent.content.content.filter((n: any) => n.isText);
    const textIndex = textNodes.findIndex((n: any) => n.text === doc.textContent?.slice(pos, pos + (n.text?.length || 0)));
    if (textIndex !== -1) {
      path.push(`text[${textIndex}]`);
    }
  }

  return path.join('>');
}

/**
 * 计算内容哈希
 */
function computeHash(text: string): string {
  // 简化哈希：取前50字符+长度+后20字符
  const fingerprint = text.slice(0, 50) + '|' + text.length + '|' + text.slice(-20);
  try {
    return btoa(unescape(encodeURIComponent(fingerprint))).slice(0, 16);
  } catch {
    return fingerprint.slice(0, 16);
  }
}

function handleSave() {
  if (!editor.value) return;

  const html = editor.value.getHTML();
  const highlights = extractHighlights();

  emit('save', { content: html, highlights });
}

function handleCancel() {
  emit('cancel');
}

watch(() => props.content, (newVal) => {
  if (!editor.value) return;
  const current = editor.value.getHTML();
  if (newVal !== current) {
    editor.value.commands.setContent(newVal || '<p></p>', false);
  }
}, { immediate: true });

onBeforeUnmount(() => {
  editor.value?.destroy();
});
</script>

<style scoped>
.edit-mode {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.editor-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  padding: 10px 12px;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
}

.toolbar-group {
  display: flex;
  align-items: center;
  gap: 2px;
}

.group-label {
  font-size: 11px;
  color: #94a3b8;
  margin-right: 4px;
  font-weight: 600;
}

.toolbar-divider {
  width: 1px;
  height: 24px;
  background: #e2e8f0;
  margin: 0 4px;
}

.toolbar-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: #64748b;
  cursor: pointer;
  transition: all 0.2s;
  font-size: 14px;
}

.toolbar-btn:hover {
  background: #f1f5f9;
  color: #334155;
}

.toolbar-btn.active {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
}

.color-btn {
  width: 28px;
  height: 28px;
  position: relative;
}

.color-btn.yellow { color: #fbbf24; }
.color-btn.green { color: #34d399; }
.color-btn.red { color: #f87171; }
.color-btn.blue { color: #60a5fa; }

.color-btn.active {
  background: currentColor;
}

.color-btn.active .color-dot {
  background: white;
  box-shadow: 0 0 0 2px currentColor;
}

.color-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: currentColor;
  box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.8), 0 0 0 3px currentColor;
}

.editor-wrapper {
  border: 2px solid #e2e8f0;
  border-radius: 12px;
  overflow: hidden;
  background: #ffffff;
}

.editor-wrapper:focus-within {
  border-color: #667eea;
  box-shadow: 0 0 0 4px rgba(102, 126, 234, 0.1);
}

.editor-content {
  min-height: 300px;
  max-height: 500px;
  overflow-y: auto;
}

.editor-content :deep(.ProseMirror) {
  padding: 20px;
  outline: none;
  line-height: 1.8;
  font-size: 15px;
  color: #334155;
}

.editor-content :deep(.ProseMirror p.is-editor-empty:first-child::before) {
  content: attr(data-placeholder);
  float: left;
  color: #94a3b8;
  pointer-events: none;
  height: 0;
}

.editor-content :deep(.ProseMirror h1) {
  font-size: 28px;
  font-weight: 700;
  margin: 24px 0 16px;
  color: #1e293b;
}

.editor-content :deep(.ProseMirror h2) {
  font-size: 22px;
  font-weight: 600;
  margin: 20px 0 12px;
  color: #334155;
}

.editor-content :deep(.ProseMirror h3) {
  font-size: 18px;
  font-weight: 600;
  margin: 16px 0 10px;
  color: #475569;
}

.editor-content :deep(.ProseMirror p) { margin: 12px 0; }
.editor-content :deep(.ProseMirror ul),
.editor-content :deep(.ProseMirror ol) { margin: 12px 0; padding-left: 24px; }
.editor-content :deep(.ProseMirror li) { margin: 6px 0; }
.editor-content :deep(.ProseMirror blockquote) {
  border-left: 4px solid #e2e8f0;
  padding-left: 16px;
  margin: 16px 0;
  color: #64748b;
  font-style: italic;
}
.editor-content :deep(.ProseMirror pre) {
  background: #f8fafc;
  padding: 16px;
  border-radius: 8px;
  overflow-x: auto;
  font-family: monospace;
  font-size: 14px;
}
.editor-content :deep(.ProseMirror hr) {
  border: none;
  border-top: 2px solid #e2e8f0;
  margin: 24px 0;
}

/* 高亮样式 */
.editor-content :deep(mark[data-color="#fbbf24"]) {
  background: rgba(251, 191, 36, 0.4) !important;
  border-bottom: 2px solid #fbbf24;
  padding: 2px 4px;
  border-radius: 3px;
}
.editor-content :deep(mark[data-color="#34d399"]) {
  background: rgba(52, 211, 153, 0.4) !important;
  border-bottom: 2px solid #34d399;
  padding: 2px 4px;
  border-radius: 3px;
}
.editor-content :deep(mark[data-color="#f87171"]) {
  background: rgba(248, 113, 113, 0.4) !important;
  border-bottom: 2px solid #f87171;
  padding: 2px 4px;
  border-radius: 3px;
}
.editor-content :deep(mark[data-color="#60a5fa"]) {
  background: rgba(96, 165, 250, 0.4) !important;
  border-bottom: 2px solid #60a5fa;
  padding: 2px 4px;
  border-radius: 3px;
}

.editor-stats {
  display: flex;
  gap: 16px;
  justify-content: flex-end;
  padding: 8px 16px;
  background: #f8fafc;
  border-top: 1px solid #e2e8f0;
  font-size: 12px;
  color: #64748b;
}

.stat-highlights {
  color: #667eea;
  font-weight: 600;
}

.edit-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
}

.btn-secondary {
  padding: 10px 24px;
  font-size: 14px;
  font-weight: 600;
  color: #64748b;
  background: #f1f5f9;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
}

.btn-secondary:hover {
  background: #e2e8f0;
  color: #475569;
}

.btn-primary {
  padding: 10px 24px;
  font-size: 14px;
  font-weight: 600;
  color: #ffffff;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border: none;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
  box-shadow: 0 2px 8px rgba(102, 126, 234, 0.3);
}

.btn-primary:hover:not(:disabled) {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
}

.btn-primary:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>