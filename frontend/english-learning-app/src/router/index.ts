// src/router/index.ts
import {createRouter, createWebHistory} from 'vue-router';

const routes = [
    {
        path: '/treespace',
        name: 'TreeSpace',
        component: () => import("@/views/TreeSpace.vue"),
        meta: {title: '知识树'}
    },
    {
        path: '/pomodoro',
        name: 'Pomodoro',
        component: () => import('@/views/PomodoroSpace.vue'),
        meta: {title: '番茄钟'}
    },
    // 数据仪表盘路由
    {
        path: '/',
        name: 'Dashboard',
        component: () => import('@/views/DashboardView.vue'),
        meta: {title: '数据仪表盘'}
    },
    // ==================== RAG 知识检索系统路由（新增）====================
    {
        path: '/rag',
        name: 'RAGCenter',
        component: () => import('@/views/RAGCenter.vue'),
        meta: {title: '智能知识检索'}
    },
    {
        path: '/rag/results',
        name: 'RAGResults',
        component: () => import('@/components/rag/RAGResults.vue'),
        props: (route: { query: { q: string; }; state: { results: any; suggestions: any; }; }) => ({
            query: route.query.q as string || '',
            results: route.state?.results || [],
            suggestions: route.state?.suggestions || []
        }),
        meta: {title: '搜索结果'}
    },
    {
        path: '/rag/search',
        name: 'RAGSearch',
        redirect: (to: { query: { q: any; }; }) => {
            // 如果有查询参数，重定向到结果页
            if (to.query.q) {
                return {name: 'RAGResults', query: {q: to.query.q}};
            }
            return {name: 'RAGCenter'};
        }
    }
];

const router = createRouter({
    history: createWebHistory(),
    routes
});

// 动态设置页面标题
router.beforeEach((to, _from, next) => {
    const title = to.meta.title as string;
    if (title) {
        document.title = `${title} - 打卡学习`;
    }
    next();
});

export default router;