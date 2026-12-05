# XRSS

自托管多用户 RSS 聚合服务端与 Material You (MD3) 跨平台 Tauri v2 阅读客户端。

## 核心特性

### 服务端 (`xrss serve`)
- **单一 Rust 二进制 + 内嵌 Web SPA**：基于 `axum`、`tokio`、`toasty`（默认 SQLite，支持 `db-postgres` / `db-mysql` features）与 `rust-embed`。
- **多用户与权限管理**：Argon2id 密码哈希、JWT Web 会话、API Key 管理与管理员控制台。
- **全格式订阅与智能抓取**：支持 RSS 2.0 / Atom 1.0 / JSON Feed 1.0 & 1.1、HTML 网站自动探测订阅源、ETag / Last-Modified 条件抓取、后台定时轮询与指数退避、OPML 2.0 导入导出。
- **正文抓取与规则引擎**：支持自定义 CSS 选择器 (`scraper_rules`) 与启发式 Readability 全文提取、`blocklist_rules` / `keeplist_rules` 正则过滤、`rewrite_rules`（`add_image_title`、`add_dynamic_image`、`nl2br`、`convert_text_link`、`remove(...)`、`replace(...)`）与 HMAC-SHA256 签名媒体代理。
- **JS 插件路由引擎（类 RSSHub）**：内置受限 QuickJS 沙箱，支持从 [xrss-source](https://github.com/waittide/xrss-source) 或多个自定义插件市场订阅与 SHA-256 校验安装，将不支持 RSS 的网站解析为 `/hub/<plugin>/<route>`（RSS 2.0 / Atom / JSON Feed）及原生 `xrss-plugin://` 订阅源。
- **开放同步协议**：
  - **Miniflux REST API v1**：`/v1/*`（`X-Auth-Token` / HTTP Basic Auth）
  - **Fever API**：`/fever/`（`MD5(username:password)`）
  - **Google Reader API**：`/accounts/ClientLogin` + `/reader/api/0/*`

### 客户端 (`apps/xrss-app`, Tauri v2)
- **多账户统一网关**：
  - 内置离线 **Local** 账户（独立 SQLite 存储 + OPML 导入导出 + 本地抓取）
  - 远程云端同步账户：**XRSS / Miniflux v1**、**Fever API**、**Google Reader / FreshRSS**（凭据经 AES-256-GCM 加密持久化）
- **ReadYou 风格 Material You (MD3) 界面**（`web/src/client/`）：
  - 动态单种子色 OKLCH 调色板、明/暗/跟随系统、AMOLED 纯黑模式
  - 响应式三栏/双栏/单栏布局（订阅分组 → 文章流 → 阅读器）
  - 一键抓取全文、**仿生阅读 (Bionic Reading)**、**大声朗读 (TTS)**、排版定制（字体/字号/行高/宽度）与图片灯箱
- **无头网关模式**：支持 `--headless-gateway 127.0.0.1:8093` 便于浏览器调试与自动化测试。

## 目录结构

```text
xrss/
├── crates/
│   ├── xrss-core/      # 领域模型、toasty 持久化、RSS/Atom/JSON 解析、Readability、规则与 OPML
│   └── xrss/           # xrss CLI & 服务端二进制（`xrss serve`）：Web API、Miniflux/Fever/GReader 协议与内嵌 SPA
├── apps/
│   └── xrss-app/       # Tauri v2 跨平台客户端：本地引擎、多协议同步网关与内嵌 ReadYou SPA
└── web/                # pnpm + Vue 3 + TypeScript + Tailwind CSS v4 + MD3 设计系统
    ├── index.html      # Server 管理/阅读入口 -> dist-server
    └── client.html     # Client 阅读器入口    -> dist-client
```

## 快速开始

### Docker 部署（推荐）

镜像已发布至 GitHub Container Registry（支持 `linux/amd64` 与 `linux/arm64`，内置 SQLite / PostgreSQL / MySQL 支持）：

```bash
docker compose up -d
```

或直接运行：

```bash
docker run -d \
  --name xrss \
  --restart unless-stopped \
  -p 8092:8092 \
  -v ./data:/data \
  ghcr.io/waittide/xrss:latest
```

### 从源码运行

```bash
# 1. 安装前端依赖并构建 Server 与 Client 双入口产物
pnpm --dir web install
pnpm --dir web run build

# 2. 启动服务端（默认监听 0.0.0.0:8092，数据存放在 ./data）
cargo run -p xrss -- serve --bind 127.0.0.1:8092 --data-dir ./data

# 3. 启动 Tauri 桌面客户端（或无头网关模式）
cargo run --manifest-path apps/xrss-app/Cargo.toml
cargo run --manifest-path apps/xrss-app/Cargo.toml -- --headless-gateway 127.0.0.1:8093
```

## 开发与验证

```bash
# Rust 格式化、静态检查与全量测试（服务端工作空间）
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Tauri 客户端静态检查与四协议端到端网关测试
cargo fmt --manifest-path apps/xrss-app/Cargo.toml -- --check
cargo clippy --manifest-path apps/xrss-app/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path apps/xrss-app/Cargo.toml

# 前端类型检查与双入口生产构建
pnpm --dir web run build
```

## 许可证

MIT License
