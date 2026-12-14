import { components } from '../component/catalog.mjs';
import { docsRoute, sitePath } from './markdown.mjs';
import workspaceManifest from '../../Cargo.toml?raw';

const base = import.meta.env.BASE_URL;
const markdown = import.meta.glob('../../docs/**/*.md', { eager: true });

export const projectName = 'GPUI Material';

export function pageTitle(title = '') {
  return title && !title.includes(projectName) ? `${title} · ${projectName}` : title || projectName;
}

export const guides = Object.entries(markdown).map(([file, module]) => ({
  route: docsRoute(file.replace(/^\.\.\/\.\.\//, '')),
  module,
}));

export const copy = {
  en: {
    docs: 'Docs',
    components: 'Components',
    themeNav: 'Theme',
    api: 'API',
    search: 'Search',
    skip: 'Skip to content',
    theme: 'Theme',
    light: 'Light',
    dark: 'Dark',
    system: 'System',
    language: '中文',
    menu: 'Menu',
    releases: 'Releases',
    contribute: 'Contribute',
    close: 'Close',
    capabilities: 'Highlights',
    architecture: 'Architecture',
    preview: 'Live preview',
    componentPreview: 'Component preview',
    previewBadge: 'Rust · WASM',
    frontendLicenses: 'Licenses',
    onThisPage: 'On this page',
    source: 'Source',
    imports: 'Import',
    usage: 'Usage',
    examples: 'Preview',
    references: 'References',
    copyCode: 'Copy',
    copiedCode: 'Copied',
    overview: 'Components',
    setup: 'Get started',
    themeGuide: 'Theme & Tokens',
    allGuides: 'Overview',
    feature: 'Cargo feature',
    headline: 'Material 3 Expressive for GPUI',
    introduction: 'Native Rust components, semantic themes, and adaptive layouts for desktop apps.',
    catalogIntro: 'Explore components by group or filter by name.',
    catalogFilter: 'Filter components…',
    catalogAll: 'All',
    catalogEmpty: 'No matching components.',
    catalogOptionalNote: 'Optional components require their Cargo feature.',
    prevPage: 'Previous',
    nextPage: 'Next',
    codeTab: 'Code',
    previewTab: 'Preview',
  },
  zh: {
    docs: '文档',
    components: '组件',
    themeNav: '主题',
    api: 'API',
    search: '搜索',
    skip: '跳到正文',
    theme: '主题',
    light: '浅色',
    dark: '深色',
    system: '系统',
    language: 'EN',
    menu: '菜单',
    releases: '发布',
    contribute: '贡献',
    close: '关闭',
    capabilities: '核心能力',
    architecture: '分层架构',
    preview: '实时预览',
    componentPreview: '组件预览',
    previewBadge: 'Rust · WASM',
    frontendLicenses: '许可证',
    onThisPage: '目录',
    source: '源码',
    imports: '导入',
    usage: '用法',
    examples: '预览',
    references: '参考',
    copyCode: '复制',
    copiedCode: '已复制',
    overview: '组件目录',
    setup: '快速开始',
    themeGuide: '主题与 Token',
    allGuides: '文档总览',
    feature: 'Cargo feature',
    headline: '面向 GPUI 的 Material 3 组件库',
    introduction: '原生 Rust 桌面控件、语义主题与自适应布局。',
    catalogIntro: '按分类浏览组件，或输入名称快速筛选。',
    catalogFilter: '筛选组件…',
    catalogAll: '全部',
    catalogEmpty: '无匹配组件。',
    catalogOptionalNote: '标注 Cargo feature 的组件需按需启用。',
    prevPage: '上一页',
    nextPage: '下一页',
    codeTab: '代码',
    previewTab: '预览',
  },
};

export const groups = {
  basic: { en: 'Basic', zh: '基础' },
  form: { en: 'Form', zh: '表单' },
  layout: { en: 'Layout', zh: '布局' },
  advanced: { en: 'Advanced', zh: '高级' },
};

export const componentIndex = components.toSorted((left, right) => left.title.localeCompare(right.title, 'en'));

export const capabilities = [
  {
    title: { en: 'Actions & Forms', zh: '操作与表单' },
    text: { en: 'Buttons, selection controls, and IME-ready text fields.', zh: '按钮、选择控件与原生输入法文本字段。' },
    components: ['button', 'text-field', 'exposed-dropdown'],
  },
  {
    title: { en: 'Overlays & Feedback', zh: '浮层与反馈' },
    text: { en: 'Dialogs, sheets, menus, popovers, and snackbars.', zh: '对话框、面板、菜单、浮层与消息条。' },
    components: ['dialog', 'sheet', 'snackbar'],
  },
  {
    title: { en: 'Adaptive Layouts', zh: '自适应布局' },
    text: { en: 'Breakpoint navigation and responsive multi-pane views.', zh: '断点导航与响应式多窗格布局。' },
    components: ['adaptive-layout', 'list-detail', 'supporting-pane'],
  },
];

export const layers = [
  {
    name: 'gpui_material',
    title: { en: 'Components', zh: '组件门面' },
    text: { en: 'Core controls and feature-gated optional families.', zh: '核心控件与按需启用的可选组件。' },
    route: 'component',
  },
  {
    name: 'gpui_material::theme',
    title: { en: 'Theme', zh: '纯主题层' },
    text: { en: 'Pure-Rust color, typography, shape, and motion tokens.', zh: '纯 Rust 颜色、排版、形状与动效 Token。' },
    route: 'docs/theme/theme',
  },
  {
    name: 'gpui_material::foundation',
    title: { en: 'Foundation', zh: '基础适配' },
    text: { en: 'Window root, ripples, shapes, and gpui-base projection.', zh: '窗口根节点、涟漪、形状与 Base 投影。' },
    route: 'docs/architecture',
  },
];

export const api = 'https://docs.rs/gpui-material/latest/gpui_material/';
const workspacePackage = workspaceManifest.split('[workspace.package]')[1]?.split(/^\[/m)[0];
export const packageVersion = workspacePackage?.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
if (!packageVersion) throw new Error('Missing version in [workspace.package]');

export function pagePath(route, lang) {
  return sitePath(base, [lang === 'zh' ? 'zh-CN' : '', route].filter(Boolean).join('/'));
}

export function sidebar(lang, kind) {
  const t = copy[lang];
  if (kind === 'component') {
    return [
      { title: t.components, items: [{ label: t.overview, route: 'component' }] },
      ...Object.entries(groups).map(([group, title]) => ({
        title: title[lang],
        items: componentIndex
          .filter((item) => item.group === group)
          .map((item) => ({ label: item.title, route: `component/${item.slug}` })),
      })),
    ];
  }

  return [
    {
      title: t.docs,
      items: [
        { label: t.allGuides, route: 'docs' },
        { label: t.setup, route: 'docs/integration' },
        { label: lang === 'zh' ? '实战手册' : 'Cookbook', route: 'docs/cookbook' },
        { label: lang === 'zh' ? '组件概览' : 'Components', route: 'docs/component' },
      ],
    },
    {
      title: t.themeGuide,
      items: [
        { label: lang === 'zh' ? '主题系统' : 'Theme system', route: 'docs/theme/theme' },
        { label: lang === 'zh' ? 'Token 索引' : 'Token index', route: 'docs/theme/token-index' },
      ],
    },
    {
      title: t.architecture,
      items: [
        { label: lang === 'zh' ? '架构与依赖' : 'Architecture', route: 'docs/architecture' },
        { label: lang === 'zh' ? '设计依据' : 'Design sources', route: 'docs/design-sources' },
        { label: lang === 'zh' ? '开发指南' : 'Development', route: 'docs/development' },
        { label: t.releases, route: 'docs/release' },
      ],
    },
  ];
}

export function docPager(lang, route) {
  const flat = sidebar(lang, 'docs').flatMap((section) => section.items);
  const idx = flat.findIndex((item) => item.route === route);
  if (idx === -1) return { prev: null, next: null };
  return {
    prev: idx > 0 ? flat[idx - 1] : null,
    next: idx + 1 < flat.length ? flat[idx + 1] : null,
  };
}
