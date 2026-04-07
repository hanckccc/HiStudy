// src/constants/musicConfig.ts
import type { PomodoroType, MusicConfig } from '@/api/types';

// 默认音乐配置
export const DEFAULT_MUSIC_CONFIG: Record<PomodoroType, MusicConfig> = {
    study: {
        type: 'study',
        name: '学习白噪音',
        url: '/audio/study-white-noise.mp3',
        icon: 'Reading',
    },
    sport: {
        type: 'sport',
        name: '运动激情音乐',
        url: '/audio/sport-energy.mp3',
        icon: 'Basketball',
    },
    meditation: {
        type: 'meditation',
        name: '冥想白噪音',
        url: '/audio/meditation-calm.mp3',
        icon: 'Moon',
    },
    other: {
        type: 'other',
        name: '无音乐',
        url: '',
        icon: 'Mute',
    },
};

// 类型选项
export const POMODORO_TYPE_OPTIONS = [
    { label: '学习', value: 'study', icon: 'Reading', color: '#409EFF' },
    { label: '运动', value: 'sport', icon: 'Basketball', color: '#67C23A' },
    { label: '冥想', value: 'meditation', icon: 'Moon', color: '#909399' },
    { label: '其他', value: 'other', icon: 'More', color: '#E6A23C' },
] as const;

// 默认番茄钟时长配置
export const DEFAULT_POMODORO_DURATION = 25;
export const DEFAULT_BREAK_DURATION = 5;
export const MAX_POMODORO_PER_PLAN = 4;