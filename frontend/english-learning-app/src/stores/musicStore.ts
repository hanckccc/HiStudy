// src/stores/musicStore.ts
import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { PomodoroType } from '@/api/types';
import { DEFAULT_MUSIC_CONFIG } from '@/constants/musicConfig';

export const useMusicStore = defineStore('music', () => {
    // 状态
    const isPlaying = ref(false);
    const currentSrc = ref('');
    const volume = ref(80);
    const currentConfigId = ref<number | null>(null);
    const musicType = ref<'default' | 'custom'>('default');
    const pomodoroType = ref<PomodoroType>('study');

    // 计算属性
    const hasMusic = computed(() => !!currentSrc.value);

    // 获取音乐源 - 修复：使用正确的属性名
    const getMusicSrc = (config: {
        type: PomodoroType;
        useDefaultMusic?: boolean;  // 改为可选，因为可能传入 use_default_music
        use_default_music?: boolean; // 支持两种命名
        musicUrl?: string;
        music_url?: string;  // 支持两种命名
    }): string | null => {
        if (config.type === 'other') return null;

        // 兼容两种属性命名
        const useDefault = config.useDefaultMusic ?? config.use_default_music ?? true;

        if (useDefault) {
            return DEFAULT_MUSIC_CONFIG[config.type]?.url || null;
        }

        // 兼容两种属性命名
        const url = config.musicUrl ?? config.music_url;
        return url || null;
    };

    // 开始播放 - 修复：使用正确的属性名
    const startMusic = (config: {
        id: number;
        type: PomodoroType;
        useDefaultMusic?: boolean;
        use_default_music?: boolean;
        musicUrl?: string;
        music_url?: string;
    }) => {
        console.log('MusicStore: startMusic called with', config);

        const src = getMusicSrc(config);
        console.log('MusicStore: resolved src =', src);

        if (!src) {
            console.log('MusicStore: no src, stopping music');
            stopMusic();
            return;
        }

        // 如果同一个配置且已经在播放，不重复加载
        if (currentConfigId.value === config.id && isPlaying.value && currentSrc.value === src) {
            console.log('MusicStore: same config already playing, skipping');
            return;
        }

        currentSrc.value = src;
        currentConfigId.value = config.id;

        // 兼容两种属性命名
        const useDefault = config.useDefaultMusic ?? config.use_default_music ?? true;
        musicType.value = useDefault ? 'default' : 'custom';

        pomodoroType.value = config.type;
        isPlaying.value = true;

        console.log('MusicStore: music started, currentConfigId =', config.id);
    };

    // 暂停
    const pauseMusic = () => {
        console.log('MusicStore: pauseMusic');
        isPlaying.value = false;
    };

    // 恢复播放
    const resumeMusic = () => {
        console.log('MusicStore: resumeMusic, currentSrc =', currentSrc.value);
        if (currentSrc.value) {
            isPlaying.value = true;
        }
    };

    // 停止
    const stopMusic = () => {
        console.log('MusicStore: stopMusic');
        isPlaying.value = false;
        currentSrc.value = '';
        currentConfigId.value = null;
    };

    // 设置音量
    const setVolume = (val: number) => {
        volume.value = Math.max(0, Math.min(100, val));
    };

    // 切换播放状态
    const togglePlay = () => {
        if (currentSrc.value) {
            isPlaying.value = !isPlaying.value;
        }
    };

    return {
        isPlaying,
        currentSrc,
        volume,
        currentConfigId,
        musicType,
        pomodoroType,
        hasMusic,
        getMusicSrc,
        startMusic,
        pauseMusic,
        resumeMusic,
        stopMusic,
        setVolume,
        togglePlay,
    };
});