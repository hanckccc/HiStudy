// src/composables/useTextHighlighter.ts
import type { Highlight } from '@/api/types';

export interface PreciseHighlight extends Highlight {
    path?: string;           // DOM路径: body>h1[1]>text[0]
    parentTag?: string;      // 父标签: h1, p, li
    textIndex?: number;      // 第几个相同文本 (1-based)
    contextBefore?: string;   // 前20字符
    contextAfter?: string;   // 后20字符
    contentHash?: string;    // 段落内容哈希
}

export function useTextHighlighter() {

    /**
     * 精准渲染高亮 - DOM路径优先策略
     */
    function renderHighlights(
        html: string,
        highlights: PreciseHighlight[],
        isCloze: boolean
    ): string {
        const validHighlights = highlights.filter(h => h?.text?.trim());
        if (!validHighlights.length) return html;

        const parser = new DOMParser();
        const doc = parser.parseFromString(html, 'text/html');

        // 按优先级排序：有path的优先
        const sorted = [...validHighlights].sort((a, b) => {
            const score = (h: PreciseHighlight) =>
                (h.path ? 4 : 0) + (h.parentTag ? 2 : 0) + (h.textIndex ? 1 : 0);
            return score(b) - score(a);
        });

        const highlightedNodes = new Set<Node>();

        for (const h of sorted) {
            const success = tryLocateAndHighlight(doc.body, h, isCloze, highlightedNodes);
            if (!success) {
                console.warn('定位失败:', h.text, '路径:', h.path);
            }
        }

        return doc.body.innerHTML;
    }

    /**
     * 尝试多种策略定位并高亮
     */
    function tryLocateAndHighlight(
        root: Node,
        highlight: PreciseHighlight,
        isCloze: boolean,
        highlightedNodes: Set<Node>
    ): boolean {
        const { text, path, parentTag, textIndex, contextBefore, contextAfter } = highlight;

        // 策略1: DOM路径定位 (最精确)
        if (path) {
            const targetNode = findNodeByPath(root, path);
            if (targetNode) {
                const success = highlightInNode(targetNode, text, highlight.color, isCloze, highlightedNodes, textIndex);
                if (success) {
                    console.log('✓ 路径定位成功:', path, '文本:', text);
                    return true;
                }
            }
        }

        // 策略2: 父标签 + 第N个文本
        if (parentTag) {
            const elements = Array.from((root as Element).querySelectorAll(parentTag));
            for (const el of elements) {
                if (isAlreadyHighlighted(el, highlightedNodes)) continue;

                // 检查上下文匹配
                const elText = el.textContent || '';
                if (contextBefore || contextAfter) {
                    const match = checkContextMatch(elText, text, contextBefore || '', contextAfter || '');
                    if (!match) continue;
                }

                const success = highlightInNode(el, text, highlight.color, isCloze, highlightedNodes, textIndex);
                if (success) {
                    console.log('✓ 父标签定位成功:', parentTag, '文本:', text);
                    return true;
                }
            }
        }

        // 策略3: 全局第N个匹配
        if (textIndex !== undefined) {
            const success = findNthOccurrence(root, text, textIndex, highlight.color, isCloze, highlightedNodes);
            if (success) {
                console.log('✓ 第N个匹配成功:', textIndex, '文本:', text);
                return true;
            }
        }

        // 策略4: 第一个匹配 (兜底)
        const success = findNthOccurrence(root, text, 1, highlight.color, isCloze, highlightedNodes);
        if (success) {
            console.log('✓ 第一个匹配成功 (兜底):', text);
            return true;
        }

        return false;
    }

    /**
     * 通过DOM路径查找节点
     * 路径格式: body>h1[1]>text[0] 或 body>div[2]>p[1]
     */
    function findNodeByPath(root: Node, path: string): Node | null {
        try {
            const parts = path.split('>');
            let current: Node = root;

            for (const part of parts.slice(1)) { // 跳过 'body'
                if (!part) continue;

                // 解析: tagName[index] 或 tagName
                const match = part.match(/^(\w+)(?:\[(\d+)\])?$/);
                if (!match) {
                    console.warn('路径解析失败:', part);
                    return null;
                }

                const [, tagName, indexStr] = match;
                const index = indexStr ? parseInt(indexStr) : 0;

                // 找到所有匹配标签的子节点
                const children = Array.from(current.childNodes).filter(n => {
                    if (n.nodeType === Node.ELEMENT_NODE) {
                        return (n as Element).tagName.toLowerCase() === tagName.toLowerCase();
                    }
                    if (n.nodeType === Node.TEXT_NODE && tagName === 'text') {
                        return n.textContent?.trim().length > 0;
                    }
                    return false;
                });

                if (index >= children.length) {
                    console.warn('路径索引越界:', part, '只有', children.length, '个子节点');
                    return null;
                }

                current = children[index];
            }

            return current;
        } catch (e) {
            console.error('路径查找错误:', e);
            return null;
        }
    }

    /**
     * 在指定节点内高亮文本
     */
    function highlightInNode(
        node: Node,
        searchText: string,
        color: string,
        isCloze: boolean,
        highlightedNodes: Set<Node>,
        textIndex?: number
    ): boolean {
        const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT, null, false);
        let occurrence = 0;
        let textNode: Node | null;

        while (textNode = walker.nextNode()) {
            const parent = textNode.parentNode;
            if (!parent || highlightedNodes.has(textNode) || highlightedNodes.has(parent)) {
                continue;
            }

            const text = (textNode as Text).textContent || '';
            let pos = 0;

            while ((pos = text.indexOf(searchText, pos)) !== -1) {
                occurrence++;

                if (textIndex === undefined || occurrence === textIndex) {
                    const success = splitAndHighlight(
                        textNode as Text,
                        pos,
                        pos + searchText.length,
                        searchText,
                        color,
                        isCloze,
                        highlightedNodes
                    );
                    if (success) return true;
                }

                pos += searchText.length;
            }
        }

        return false;
    }

    /**
     * 全局查找第N个匹配
     */
    function findNthOccurrence(
        root: Node,
        searchText: string,
        n: number,
        color: string,
        isCloze: boolean,
        highlightedNodes: Set<Node>
    ): boolean {
        const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null, false);
        let occurrence = 0;
        let textNode: Node | null;

        while (textNode = walker.nextNode()) {
            const parent = textNode.parentNode;
            if (!parent || highlightedNodes.has(textNode) || highlightedNodes.has(parent)) {
                continue;
            }

            const text = (textNode as Text).textContent || '';
            let pos = 0;

            while ((pos = text.indexOf(searchText, pos)) !== -1) {
                occurrence++;

                if (occurrence === n) {
                    return splitAndHighlight(
                        textNode as Text,
                        pos,
                        pos + searchText.length,
                        searchText,
                        color,
                        isCloze,
                        highlightedNodes
                    );
                }

                pos += searchText.length;
            }
        }

        return false;
    }

    /**
     * 检查上下文匹配度
     */
    function checkContextMatch(
        fullText: string,
        target: string,
        before: string,
        after: string
    ): boolean {
        const index = fullText.indexOf(target);
        if (index === -1) return false;

        const actualBefore = fullText.slice(Math.max(0, index - before.length), index);
        const actualAfter = fullText.slice(index + target.length, index + target.length + after.length);

        // 模糊匹配
        const beforeMatch = similarity(actualBefore, before) > 0.7;
        const afterMatch = similarity(actualAfter, after) > 0.7;

        return beforeMatch && afterMatch;
    }

    /**
     * 文本相似度
     */
    function similarity(a: string, b: string): number {
        if (!a && !b) return 1;
        if (!a || !b) return 0;

        // 简化：包含关系或前缀匹配
        if (a.includes(b) || b.includes(a)) return 0.9;

        let matches = 0;
        const minLen = Math.min(a.length, b.length);
        for (let i = 0; i < minLen; i++) {
            if (a[i] === b[i]) matches++;
        }

        return matches / Math.max(a.length, b.length);
    }

    /**
     * 分割文本节点并插入高亮
     */
    function splitAndHighlight(
        textNode: Text,
        start: number,
        end: number,
        highlightText: string,
        color: string,
        isCloze: boolean,
        highlightedNodes: Set<Node>
    ): boolean {
        const text = textNode.textContent || '';
        const parent = textNode.parentNode;
        if (!parent) return false;

        const before = text.slice(0, start);
        const target = text.slice(start, end);
        const after = text.slice(end);

        // 创建高亮span
        const span = document.createElement('span');
        if (isCloze) {
            span.className = 'cloze-blank';
            span.setAttribute('data-answer', target);
        } else {
            span.className = `highlight-${color}`;
        }
        span.textContent = target;

        // 插入节点
        if (before) {
            parent.insertBefore(document.createTextNode(before), textNode);
        }
        parent.insertBefore(span, textNode);
        if (after) {
            parent.insertBefore(document.createTextNode(after), textNode);
        }
        parent.removeChild(textNode);

        highlightedNodes.add(span);
        if (before) highlightedNodes.add(parent.lastChild!);
        if (after) highlightedNodes.add(parent.lastChild!);

        return true;
    }

    /**
     * 检查节点是否已高亮
     */
    function isAlreadyHighlighted(node: Node, highlightedNodes: Set<Node>): boolean {
        if (highlightedNodes.has(node)) return true;

        let current: Node | null = node;
        while (current) {
            if (current.nodeType === Node.ELEMENT_NODE) {
                const el = current as Element;
                if (el.classList.contains('highlight-yellow') ||
                    el.classList.contains('highlight-green') ||
                    el.classList.contains('highlight-red') ||
                    el.classList.contains('highlight-blue') ||
                    el.classList.contains('cloze-blank')) {
                    return true;
                }
            }
            current = current.parentNode;
        }

        return false;
    }

    return {
        renderHighlights,
    };
}