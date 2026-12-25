# Victor

基于 Rust / GPUI 的视频下载管理应用。两个入口共用页面，分别初始化数据。

- Linux App 启动时任务为空，不加载样例，不模拟解析、下载或工具状态。设置仅在当前会话生效。
- 浏览器原型使用内存样例，正常场景下有效 HTTP(S) 链接返回同一份示例视频信息。

第一版尚未接入 yt-dlp 和 FFmpeg，不访问视频站点，不创建媒体文件，不持久化任务和设置。

[设计说明](docs/design.md) · [实机页面截图](docs/screenshots/README.md) · [验收记录](docs/validation.md)

## 运行 Linux 应用

工程固定使用 Rust 1.100.1、GPUI Kit 0.9.1。`rust-toolchain.toml` 会通过 rustup 选择工具链。

Ubuntu / Linux Mint 的常规开发环境需要以下开发包及可用的 Vulkan 驱动：

```bash
sudo apt install build-essential clang pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libx11-xcb-dev libssl-dev libzstd-dev libvulkan1
cargo run --locked
```

本次受限环境已将缺少的开发文件解压到 `.tools/sysroot`，可直接用包装脚本运行：

```bash
./scripts/cargo.sh run --locked
```

包装脚本只补充本地开发文件的搜索路径，普通系统安装不需要它。窗口默认 1280 × 820，最小 1000 × 680，需在图形桌面会话中运行。

## 浏览器预览

需要 Node.js，以及与依赖一致的 `wasm-bindgen-cli 0.2.130`：

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node scripts/preview.mjs
```

打开 <http://127.0.0.1:4173>。当前工作目录已准备好 `.tools/wasm-bindgen/wasm-bindgen`，预览脚本会优先使用该本地工具。也可通过 `WASM_BINDGEN` 指定工具路径。

```bash
node scripts/preview.mjs --build-only  # 仅编译
node scripts/preview.mjs --serve-only  # 服务已有构建
PORT=4180 node scripts/preview.mjs     # 自定义端口
```

浏览器预览是真实 GPUI Canvas，HTML 负责装载 WASM、模拟桌面窗口和底部 Dock。使用 WebGL2 兼容路径；本地服务提供 WASM 所需的响应头。GPUI 的 `wasm_thread` 依赖需要 `RUSTC_BOOTSTRAP=wasm_thread`，脚本只在该次 WASM 构建中设置它。修改 Rust 后重新运行预览脚本进行构建。

## 浏览器原型的页面与交互

- **下载管理**：全部、进行中、已完成、失败筛选；按标题、作者、来源搜索；任务状态和进度实时模拟。
- **新建下载**：链接校验 → 模拟解析 → 选择最佳画质 / 1080p / 720p / M4A 音频 → 编辑保存目录或选择预置目录 → 入队。
- **任务详情**：点击任务打开右侧抽屉，查看文件信息、原始链接与模拟日志。
- **偏好设置**：默认目录、画质、同时下载数在本次会话生效，只影响新任务；下载引擎状态为固定测试数据。
- **任务操作**：按状态提供暂停、继续、取消、重试、移除记录；取消和移除有确认弹窗。
- **演示场景**：点击窗口外底部 Dock 的「场景」打开 6 组共 32 个预设。切换会重置任务、搜索和未保存的输入，保留已保存的偏好与进度冻结状态。
- **模拟窗口**：标题栏支持关闭、最小化和最大化，也可双击标题栏切换大小。点击底部 Dock 的 Victor 图标可恢复窗口。关闭模拟窗口会保留当前会话，刷新网页才会重置。

按钮支持 Tab 聚焦和 Enter / 空格激活；链接框支持回车解析，Esc 关闭抽屉或弹层。目录选择使用预置测试路径，不打开系统文件选择器。

| 分组 | 可直接查看的状态 |
|---|---|
| 任务列表 | 正常数据、空列表、影音收藏、47 条任务的长列表、搜索命中、搜索无结果 |
| 下载队列 | 排队等待、全部暂停、即将完成、合并中、全部完成、已取消、下载失败（网络中断、磁盘空间不足、目录不可写） |
| 新建下载 | 待粘贴、已填链接、无效链接、解析中、解析失败、选择画质、仅音频、选择目录 |
| 任务详情 | 下载中、已暂停、音频文件、已完成、失败日志 |
| 操作确认 | 取消下载、移除记录 |
| 偏好设置 | 当前设置、音频优先、四路并发、目录为空。预填值需点击保存才生效 |

要停留在「合并中」等短暂状态，先在「场景」面板中点击「冻结进度」。冻结仅影响下载队列，「解析中」仍会在约 4 秒后显示解析结果。

## 验证

```bash
./scripts/cargo.sh test --locked --lib
cargo fmt --all -- --check
```

测试覆盖链接与目录校验、状态转换、并发排队和合并完成，以及真实 GPUI 控件的新建任务、暂停继续、取消确认、设置保存和错误恢复。

## 工程结构

```text
src/model.rs       内存任务、设置、样例、队列与状态转换
src/ui.rs          共用应用壳、输入与交互、基础视觉组件
src/ui/pages.rs    任务管理、新建下载、设置、详情抽屉
src/main.rs        Linux 原生入口
src/web.rs         WebAssembly 入口
src/ui/tests.rs    GPUI 控件交互测试
web/              最小预览宿主与生成的 WASM
assets/           原创示例缩略图、图标与授权字体
docs/             设计说明与实际运行截图
```

工程与依赖参考 FkaTool，页面层次与基本流程参考 Ytor，视觉独立设计。字体许可保存在 `assets/fonts/`；几何缩略图与图标可以用 `python3 scripts/make-art.py` 重新生成。
