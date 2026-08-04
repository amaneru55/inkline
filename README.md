# InkNest

InkNest 是项目与生态名称，Inkline（中文名“墨线”）是面向用户的产品。

Inkline 是一个本地优先、重视隐私的跨平台漫画阅读器。它首先帮助用户可靠地导入、整理和阅读自己的漫画文件；在此基础上，再通过本地 OCR、翻译和排版能力降低跨语言阅读门槛，并逐步接入网盘与在线来源。

> A private comic reader by InkNest.

## 产品目标

- **本地阅读是根基**：离线可用，资料库和阅读记录由用户掌控，不依赖账户或云服务。
- **阅读体验是核心**：桌面端先做到导入可靠、打开迅速、翻页顺滑、进度不丢失，再扩展更多来源与平台。
- **本地 AI 是差异化能力**：OCR、翻译、校对和嵌字优先在设备本地完成，外部服务始终是可选项。
- **不同来源共享一套体验**：本地文件、网盘和在线漫画最终进入统一的资料库、阅读器和任务系统。
- **扩展建立在稳定边界之上**：先用真实功能验证 `PageProvider`、任务和适配器边界，再开放插件能力。

当前不追求同时覆盖所有格式、在线站点和平台。近期唯一主线是完成桌面端本地漫画阅读闭环。

## 已实现的基础

- Tauri 2 + React 19 + TypeScript 桌面应用骨架，以及 Vite、Tailwind CSS、HeroUI、Motion 和 TanStack 基础设施。
- 中英文界面、可持久化的主题/明暗模式/语言设置，以及原生菜单、系统托盘、关闭到托盘和窗口状态恢复。
- 漫画、章节、页面、来源、书架条目、阅读进度和阅读器偏好的第一版领域模型与 Zod 边界校验。
- Rust + SQLite 本地资料库：目标 schema v1、Series/Book/Release/Asset 持久化、书架快照和阅读进度读写；已知开发期草稿库会直接重建。
- 本地图片文件夹递归导入：目录选择或手动路径、图片过滤、自然排序、持久化及导入结果查看。
- 最小本地书架界面，以及由共享 reader 状态驱动的单页阅读、前后翻页、RTL 键盘导航和阅读进度恢复。
- Biome、Vitest、Rust 单元测试、Storybook 和统一的 `Makefile` 开发命令。

这里的“已实现”表示代码能力已经存在，不等于已经达到可发布产品质量。当前阅读器仍嵌在导入面板中，尚缺独立信息架构、缩放和完整阅读模式；资料库也还缺少删除、重扫、去重和元数据编辑等生命周期能力。

## Roadmap

完整路线图见 [docs/ROADMAP.md](docs/ROADMAP.md)。当前阶段顺序是：

1. 将现有模型演进为作品、阅读单元、版本、实际文件、原始页面和非破坏性阅读视图。
2. 自动解析名称并分组同作品多卷、同卷不同语言/翻译/合页/单页版本，同时保存用户修正。
3. 完成自动/人工页面顺序、自动/人工封面、ZIP/CBZ 密码预检、惰性解压和临时目录清理。
4. 加入自动分页/合页、Reader v1、书签、标签、智能筛选、文件监视和备份恢复。
5. 最后按 B 资料库 + C 沉浸阅读器完成无全局 header 的桌面 Alpha 和独立设置页，再验证本地 AI 与更多来源。

路线图按可验收的产品结果推进，不为尚未确定人力和技术风险的工作承诺日期。

## 文档

- [docs/ROADMAP.md](docs/ROADMAP.md)：目标、真实现状、里程碑、验收条件和暂缓范围。
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)：目标架构、模块边界和关键数据流。
- [docs/FRONTEND_ARCHITECTURE.md](docs/FRONTEND_ARCHITECTURE.md)：前端分层、技术栈和组件模式。
- [docs/BOUNDARIES.md](docs/BOUNDARIES.md)：前端、Rust 后端和运行时校验边界。
- [docs/STORAGE.md](docs/STORAGE.md)：SQLite、本地导入和存储边界。
- [docs/CODE_STYLE.md](docs/CODE_STYLE.md)：TypeScript、Rust 和文件组织规范。
- [docs/UI_SYSTEM.md](docs/UI_SYSTEM.md)：主题、组件、可访问性和 Storybook 约定。
- [docs/I18N.md](docs/I18N.md)：国际化结构和文案规则。
- [docs/TESTING.md](docs/TESTING.md)：测试策略、覆盖率目标和性能回归检查。

## 开发

```bash
make install
make tauri-dev
```

常用命令：

```bash
make dev              # 启动 Vite dev server
make tauri-dev        # 启动 Tauri 桌面 dev app
make sb               # 启动 Storybook
make check            # 运行 Biome 检查
make test             # 运行 Vitest
make coverage         # 运行覆盖率检查
make build            # 构建前端
make rust-check       # 运行 cargo check
make verify           # 运行主要验证任务
```

构建桌面应用：

```bash
make tauri-build
```

## 当前工程原则

- React 管理交互和轻量视图状态；Rust 管理文件系统、SQLite、缓存、后台任务和其他重工作。
- Tauri 返回值在前端边界使用 Zod 校验，进入可信的核心逻辑后不重复校验。
- 用户数据写入 app config 目录中的 `settings.json` 和 `library.sqlite3`，不使用 `localStorage` 作为真实存储。
- 阅读器只消费稳定的页面资源抽象，不直接依赖文件夹、压缩包、HTTP 或 WebDAV 的实现细节。
- 长任务必须可观察、可取消、可重试，并在进入 AI、下载和批量索引阶段前完成持久化任务模型。
