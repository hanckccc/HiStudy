// extract-css.js (ES Module 版本)
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const CONFIG = {
  sourceDir: './src/components/pomodoro',
  outputDir: './src/styles/pomodoro',
  removeLottie: true
};

const vueFiles = [
  'CelebrationDanmaku.vue',
  'DanmakuLayer.vue',
  'PomodoroCard.vue',
  'PomodoroFocus.vue',
  'PomodoroForm.vue',
  'PomodoroGlobalTimer.vue',
  'PomodoroManager.vue',
  'PomodoroMiniTimer.vue',
  'PomodoroRestView.vue'
];

function extractStyle(content) {
  const match = content.match(/<style[^>]*>([\s\S]*?)<\/style>/);
  return match ? match[1].trim() : null;
}

function removeLottieReferences(content) {
  const lines = content.split('\n');
  const lottieKeywords = [
    'lottie', 'Lottie', 'LOTTIE', 
    'vue3-lottie', 'Vue3Lottie',
    'animationData', ':animationData', ':animation-data',
    'lottie.host', 'lottiefiles.com'
  ];
  
  const cleaned = lines.filter(line => {
    return !lottieKeywords.some(keyword => line.includes(keyword));
  });
  
  return cleaned.join('\n').replace(/\n{3,}/g, '\n\n');
}

console.log('🚀 开始提取 CSS...\n');

const absoluteOutputDir = path.resolve(CONFIG.outputDir);
if (!fs.existsSync(absoluteOutputDir)) {
  fs.mkdirSync(absoluteOutputDir, { recursive: true });
  console.log(`📁 创建目录: ${CONFIG.outputDir}\n`);
}

let successCount = 0;

vueFiles.forEach(filename => {
  const vuePath = path.resolve(CONFIG.sourceDir, filename);
  
  if (!fs.existsSync(vuePath)) {
    console.log(`❌ 跳过: ${filename} (文件不存在)`);
    return;
  }

  const content = fs.readFileSync(vuePath, 'utf-8');
  let css = extractStyle(content);
  
  if (!css) {
    console.log(`⚠️  ${filename} - 未找到 <style> 标签`);
    return;
  }

  if (CONFIG.removeLottie) {
    css = removeLottieReferences(css);
  }

  const cssName = filename
    .replace('.vue', '')
    .replace(/([A-Z])/g, '-$1')
    .toLowerCase()
    .slice(1) + '.css';
  
  const cssPath = path.join(absoluteOutputDir, cssName);
  
  const header = `/* ${cssName} */\n/* Extracted from: ${filename} */\n/* Generation time: ${new Date().toLocaleString()} */\n\n`;
  
  fs.writeFileSync(cssPath, header + css);
  
  const stats = fs.statSync(cssPath);
  console.log(`✅ ${filename} -> ${cssName} (${(stats.size / 1024).toFixed(2)} KB)`);
  successCount++;
});

console.log(`\n🎉 完成！成功提取 ${successCount} 个文件`);
console.log(`📁 输出目录: ${CONFIG.outputDir}`);
