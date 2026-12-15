mod pages;
#[cfg(test)]
mod tests;
use crate::model::{Action as TaskAction, *};
use gpui_kit::{
    base::input::{Input, InputEvent, InputState},
    base::{Button, TestSupportExt},
    prelude::FluentBuilder,
    *,
};
use std::{borrow::Cow, time::Duration};

const BG: u32 = 0xf5f7f8;
const WHITE: u32 = 0xffffff;
const INK: u32 = 0x203239;
const MUTED: u32 = 0x7a898f;
const LINE: u32 = 0xe6ecee;
const ACCENT: u32 = 0x168879;
const TINT: u32 = 0xe9f5f1;
const RED: u32 = 0xc15b51;

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        macro_rules! assets {
            ($($path:literal),* $(,)?) => { match path { $($path => Some(Cow::Borrowed(include_bytes!(concat!("../assets/", $path)).as_slice())),)* _ => None } };
        }
        Ok(assets![
            "art/0.png",
            "art/1.png",
            "art/2.png",
            "art/3.png",
            "art/4.png",
            "art/5.png",
            "icons/download.svg",
            "icons/plus.svg",
            "icons/grid.svg",
            "icons/settings.svg",
            "icons/pause.svg",
            "icons/play.svg",
            "icons/close.svg",
            "icons/retry.svg",
            "icons/check.svg",
            "icons/alert.svg",
            "icons/folder.svg",
            "icons/link.svg",
            "icons/arrow.svg",
            "icons/chevron.svg",
            "icons/trash.svg",
            "icons/clock.svg",
            "icons/film.svg",
            "icons/music.svg",
            "icons/search.svg",
            "icons/info.svg",
            "icons/terminal.svg"
        ])
    }
    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}
pub fn register_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/DejaVuSans.ttf")),
            Cow::Borrowed(include_bytes!("../assets/fonts/DroidSansFallbackFull.ttf")),
        ])
        .expect("register bundled fonts");
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Tasks,
    New,
    Settings,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum ParseState {
    Idle,
    Loading,
    Ready,
    Error(String),
}

pub struct Victor {
    pub model: Model,
    pub page: Page,
    filter: Filter,
    selected: Option<u64>,
    url: Entity<InputState>,
    directory: Entity<InputState>,
    settings_directory: Entity<InputState>,
    search: Entity<InputState>,
    parse: ParseState,
    parse_generation: u64,
    parse_source: String,
    quality: Quality,
    settings_quality: Quality,
    settings_concurrency: usize,
    folder_picker: bool,
    demo_menu: bool,
    toast: Option<String>,
    confirm: Option<(u64, TaskAction)>,
    _ticker: Option<Task<()>>,
}
impl Victor {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(Model::default(), window, cx)
    }

    #[cfg(any(target_family = "wasm", test))]
    pub fn prototype(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(Model::prototype(), window, cx)
    }

    fn with_model(model: Model, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("粘贴视频链接"));
        cx.subscribe(
            &url,
            |this: &mut Self, _, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    let value = this.url.read(cx).value().to_string();
                    if value != this.parse_source {
                        this.parse_source = value;
                        this.parse_generation += 1;
                        this.parse = ParseState::Idle;
                        cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } => this.parse_link(cx),
                _ => {}
            },
        )
        .detach();
        let directory = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value(model.settings.directory.clone(), window, cx);
            s
        });
        let settings_directory = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value(model.settings.directory.clone(), window, cx);
            s
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索任务名称或来源"));
        cx.subscribe(&search, |_: &mut Self, _, _: &InputEvent, cx| cx.notify())
            .detach();
        let ticker = model.is_prototype().then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(1000))
                        .await;
                    if this
                        .update(cx, |this, cx| {
                            if this.confirm.is_none() {
                                this.model.tick();
                            }
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
        Self {
            quality: model.settings.quality,
            settings_quality: model.settings.quality,
            settings_concurrency: model.settings.concurrency,
            model,
            page: Page::Tasks,
            filter: Filter::All,
            selected: None,
            url,
            directory,
            settings_directory,
            search,
            parse: ParseState::Idle,
            parse_generation: 0,
            parse_source: String::new(),
            folder_picker: false,
            demo_menu: false,
            toast: None,
            confirm: None,
            _ticker: ticker,
        }
    }
    fn navigate(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if page == Page::New && self.page != page {
            self.quality = self.model.settings.quality;
            let value = self.model.settings.directory.clone();
            self.directory
                .update(cx, |s, cx| s.set_value(value, window, cx));
        }
        if page == Page::Settings && self.page != page {
            self.settings_quality = self.model.settings.quality;
            self.settings_concurrency = self.model.settings.concurrency;
            let value = self.model.settings.directory.clone();
            self.settings_directory
                .update(cx, |s, cx| s.set_value(value, window, cx));
        }
        self.page = page;
        self.selected = None;
        self.folder_picker = false;
        self.demo_menu = false;
        cx.notify();
    }
    fn parse_link(&mut self, cx: &mut Context<Self>) {
        if !self.model.is_prototype() || self.parse == ParseState::Loading {
            return;
        }
        self.parse_source = self.url.read(cx).value().to_string();
        if let Err(error) = validate_url(&self.parse_source) {
            self.parse = ParseState::Error(error.into());
            cx.notify();
            return;
        }
        self.parse = ParseState::Loading;
        self.parse_generation += 1;
        let generation = self.parse_generation;
        let should_fail = self.model.scenario() == Some(Scenario::ParseError);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(950))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.parse_generation == generation {
                    this.parse = if should_fail {
                        ParseState::Error(
                            "暂时无法获取视频信息。请检查链接后重试，或切换到正常演示场景。".into(),
                        )
                    } else {
                        ParseState::Ready
                    };
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn add_download(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.parse != ParseState::Ready {
            return;
        }
        match self.model.add(
            &self.url.read(cx).value(),
            self.quality,
            &self.directory.read(cx).value(),
        ) {
            Ok(_) => {
                self.page = Page::Tasks;
                self.filter = Filter::Active;
                self.parse = ParseState::Idle;
                self.url.update(cx, |s, cx| s.set_value("", window, cx));
                self.search.update(cx, |s, cx| s.set_value("", window, cx));
                self.toast = Some("已加入队列，模拟下载即将开始".into());
            }
            Err(e) => self.toast = Some(e.into()),
        }
        cx.notify();
    }
    fn act(&mut self, id: u64, action: TaskAction, cx: &mut Context<Self>) {
        if matches!(action, TaskAction::Cancel | TaskAction::Remove) {
            self.confirm = Some((id, action));
        } else {
            self.model.act(id, action);
        }
        cx.notify();
    }
    fn scenario(&mut self, scenario: Scenario, window: &mut Window, cx: &mut Context<Self>) {
        if !self.model.is_prototype() {
            return;
        }
        self.model.reset(scenario);
        self.selected = None;
        self.confirm = None;
        self.demo_menu = false;
        self.filter = if scenario == Scenario::DownloadError {
            Filter::Failed
        } else {
            Filter::All
        };
        self.search.update(cx, |s, cx| s.set_value("", window, cx));
        self.parse_generation += 1;
        self.parse = ParseState::Idle;
        self.page = if scenario == Scenario::ParseError {
            Page::New
        } else {
            Page::Tasks
        };
        if scenario == Scenario::ParseError {
            self.url.update(cx, |s, cx| {
                s.set_value("https://example.com/watch?v=demo", window, cx)
            });
        }
        cx.notify();
    }
    fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let active = self
            .model
            .tasks
            .iter()
            .filter(|t| t.status.active())
            .count();
        let mut nav = div().flex().flex_col().gap(px(8.)).mt(px(38.));
        for (page, symbol, title, subtitle) in [
            (Page::Tasks, "grid", "下载管理", "你的媒体收藏"),
            (Page::New, "plus", "新建下载", "从一个链接开始"),
            (Page::Settings, "settings", "偏好设置", "让下载更合心意"),
        ] {
            let selected = self.page == page;
            nav = nav.child(
                Button::new(format!("nav-{title}"))
                    .accessibility_label(title)
                    .justify_start()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(14.))
                    .py(px(13.))
                    .rounded(px(9.))
                    .bg(rgb(if selected { TINT } else { WHITE }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(if selected { 0xdff0e9 } else { BG })))
                    .child(icon(symbol, 19., if selected { ACCENT } else { MUTED }))
                    .child(
                        div()
                            .flex_1()
                            .child(
                                text(title, 13., if selected { ACCENT } else { INK })
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(text(subtitle, 10., MUTED).mt(px(3.))),
                    )
                    .when(page == Page::Tasks && active > 0, |e| {
                        e.child(text(active.to_string(), 10., ACCENT))
                    })
                    .on_click(cx.listener(move |this, _, w, cx| this.navigate(page, w, cx))),
            );
        }
        div()
            .w(px(222.))
            .h_full()
            .flex_shrink_0()
            .bg(rgb(WHITE))
            .border_r_1()
            .border_color(rgb(LINE))
            .px(px(20.))
            .pt(px(34.))
            .pb(px(20.))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .px(px(8.))
                    .child(
                        div()
                            .size(px(36.))
                            .bg(rgb(ACCENT))
                            .rounded(px(11.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("download", 22., WHITE)),
                    )
                    .child(
                        div()
                            .child(text("victor", 23., INK).font_weight(FontWeight::BOLD))
                            .child(text("留住值得看的", 10., MUTED).mt(px(2.))),
                    ),
            )
            .child(nav)
            .child(div().flex_1())
            .child(
                div()
                    .p(px(14.))
                    .rounded(px(10.))
                    .bg(rgb(BG))
                    .child(text("好内容，慢慢看。", 12., INK).font_weight(FontWeight::SEMIBOLD))
                    .child(
                        text("把喜欢的视频，放进自己的收藏。", 10., MUTED)
                            .mt(px(7.))
                            .line_height(px(18.)),
                    )
                    .child(
                        div()
                            .mt(px(12.))
                            .flex()
                            .gap(px(6.))
                            .items_center()
                            .child(div().size(px(5.)).rounded_full().bg(rgb(ACCENT)))
                            .child(text("本地媒体工作台", 10., ACCENT)),
                    ),
            )
            .child(
                div()
                    .mt(px(22.))
                    .px(px(8.))
                    .flex()
                    .justify_between()
                    .child(text("VICTOR", 9., MUTED))
                    .child(text(
                        if self.model.is_prototype() {
                            "0.1 · 原型"
                        } else {
                            "0.1"
                        },
                        9.,
                        MUTED,
                    )),
            )
            .into_any_element()
    }
    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let (title, subtitle) = match self.page {
            Page::Tasks => ("下载管理", "收藏每一次发现，让好内容随时可看。"),
            Page::New => ("新建下载", "从一个链接开始，把喜欢的内容留下来。"),
            Page::Settings => ("偏好设置", "安排好每次下载的小细节。"),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .mb(px(26.))
            .gap(px(16.))
            .child(
                div()
                    .child(text(title, 26., INK).font_weight(FontWeight::BOLD))
                    .child(text(subtitle, 12., MUTED).mt(px(8.))),
            )
            .when(self.page == Page::Tasks, |e| {
                e.child(
                    button("new-download", "新建下载", Some("plus"), true)
                        .on_click(cx.listener(|this, _, w, cx| this.navigate(Page::New, w, cx))),
                )
            })
            .when(self.page != Page::Tasks, |e| {
                e.child(text("工作台 / ".to_string() + title, 11., MUTED))
            })
            .into_any_element()
    }
    fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self
            .model
            .tasks
            .iter()
            .filter(|t| t.status.running())
            .count();
        div()
            .h(px(42.))
            .px(px(28.))
            .border_t_1()
            .border_color(rgb(LINE))
            .bg(rgb(WHITE))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(div().size(px(5.)).rounded_full().bg(rgb(ACCENT)))
                    .child(text(format!("{running} 个任务处理中"), 10., MUTED))
                    .child(text("·", 10., MUTED))
                    .child(text(
                        if self.model.is_prototype() {
                            "yt-dlp + FFmpeg"
                        } else {
                            "下载引擎尚未接入"
                        },
                        10.,
                        MUTED,
                    )),
            )
            .when(self.model.is_prototype(), |e| {
                e.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(text("演示模式 · 所有数据仅保存在内存", 10., MUTED))
                        .child(
                            Button::new("demo-toggle")
                                .accessibility_label("演示场景")
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .child(icon("terminal", 13., ACCENT))
                                .child(text("演示场景", 10., ACCENT))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.demo_menu = !this.demo_menu;
                                    cx.notify();
                                })),
                        ),
                )
            })
            .into_any_element()
    }
    fn demo_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut panel = div()
            .occlude()
            .absolute()
            .right(px(24.))
            .bottom(px(54.))
            .w(px(250.))
            .bg(rgb(WHITE))
            .border_1()
            .border_color(rgb(LINE))
            .rounded(px(12.))
            .shadow_lg()
            .p(px(16.))
            .child(text("演示控制台", 14., INK).font_weight(FontWeight::SEMIBOLD))
            .child(
                text("切换场景会重置任务样例", 10., MUTED)
                    .mt(px(6.))
                    .mb(px(12.)),
            );
        for (i, s) in Scenario::ALL.into_iter().enumerate() {
            panel = panel.child(
                button(
                    format!("scenario-{i}"),
                    s.label(),
                    None,
                    self.model.scenario() == Some(s),
                )
                .w_full()
                .mb(px(7.))
                .on_click(cx.listener(move |this, _, w, cx| this.scenario(s, w, cx))),
            );
        }
        panel
            .child(
                button(
                    "simulation",
                    if self.model.simulation {
                        "冻结模拟进度"
                    } else {
                        "启动模拟进度"
                    },
                    Some("clock"),
                    false,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.model.simulation = !this.model.simulation;
                    cx.notify();
                })),
            )
            .into_any_element()
    }
    fn confirmation(&self, id: u64, action: TaskAction, cx: &mut Context<Self>) -> AnyElement {
        let title = self
            .model
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.title.clone())
            .unwrap_or_default();
        div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x172e3d66))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(420.))
                    .bg(rgb(WHITE))
                    .rounded(px(16.))
                    .p(px(28.))
                    .shadow_lg()
                    .child(
                        text(format!("{}？", action.label()), 20., INK)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(text(title, 12., MUTED).mt(px(14.)).line_height(px(22.)))
                    .child(
                        text(
                            if action == TaskAction::Remove {
                                "移除后仅删除这条任务记录。"
                            } else {
                                "取消后任务会停止，可稍后从任务详情中重试。"
                            },
                            12.,
                            MUTED,
                        )
                        .mt(px(10.))
                        .line_height(px(22.)),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(10.))
                            .mt(px(24.))
                            .child(button("confirm-dismiss", "返回", None, false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.confirm = None;
                                    cx.notify();
                                }),
                            ))
                            .child(
                                Button::new("confirm-action")
                                    .accessibility_label(action.label())
                                    .h(px(38.))
                                    .px(px(15.))
                                    .rounded(px(7.))
                                    .text_size(px(12.))
                                    .text_color(rgb(WHITE))
                                    .cursor_pointer()
                                    .border_1()
                                    .bg(rgb(RED))
                                    .border_color(rgb(RED))
                                    .hover(|s| s.bg(rgb(0xac4c45)))
                                    .child(action.label())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.model.act(id, action);
                                        if action == TaskAction::Remove {
                                            this.selected = None;
                                        }
                                        this.confirm = None;
                                        this.toast = Some(format!("已{}", action.label()));
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
impl Render for Victor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.page {
            Page::Tasks => self.tasks_page(cx),
            Page::New => self.new_page(cx),
            Page::Settings => self.settings_page(cx),
        };
        div()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    if this.confirm.is_some() {
                        this.confirm = None;
                    } else {
                        this.selected = None;
                        this.demo_menu = false;
                        this.folder_picker = false;
                    }
                    cx.notify();
                }
            }))
            .relative()
            .size_full()
            .flex()
            .font_family("DejaVu Sans")
            .text_size(px(13.))
            .text_color(rgb(INK))
            .bg(rgb(BG))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.))
                            .id("main-scroll")
                            .overflow_y_scroll()
                            .px(px(32.))
                            .pt(px(32.))
                            .pb(px(24.))
                            .child(self.header(cx))
                            .child(page),
                    )
                    .child(self.footer(cx)),
            )
            .when_some(
                self.selected
                    .and_then(|id| self.model.tasks.iter().find(|t| t.id == id).cloned()),
                |e, t| e.child(self.detail(&t, cx)),
            )
            .when(self.demo_menu, |e| e.child(self.demo_panel(cx)))
            .when_some(self.toast.clone(), |e, message| {
                e.child(
                    div()
                        .absolute()
                        .bottom(px(58.))
                        .left(px(250.))
                        .max_w(px(650.))
                        .px(px(18.))
                        .py(px(13.))
                        .bg(rgb(INK))
                        .rounded(px(10.))
                        .shadow_lg()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(text(message, 12., WHITE))
                        .child(icon_button("dismiss-toast", "close").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.toast = None;
                                cx.notify();
                            },
                        ))),
                )
            })
            .when_some(self.confirm, |e, (id, action)| {
                e.child(self.confirmation(id, action, cx))
            })
    }
}
fn text(value: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .text_color(rgb(color))
        .child(value.into())
}
fn icon(name: &'static str, size: f32, color: u32) -> impl IntoElement {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(size))
        .text_color(rgb(color))
        .flex_shrink_0()
}
fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    symbol: Option<&'static str>,
    primary: bool,
) -> Button {
    let label = label.into();
    Button::new(id)
        .accessibility_label(label.clone())
        .h(px(38.))
        .px(px(15.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .rounded(px(7.))
        .border_1()
        .border_color(rgb(if primary { ACCENT } else { LINE }))
        .bg(rgb(if primary { ACCENT } else { WHITE }))
        .text_color(rgb(if primary { WHITE } else { INK }))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(if primary { 0x10776b } else { 0xf0f5f4 })))
        .children(symbol.map(|name| icon(name, 15., if primary { WHITE } else { MUTED })))
        .child(label)
}
fn icon_button(id: impl Into<ElementId>, symbol: &'static str) -> Button {
    let label = match symbol {
        "pause" => "暂停",
        "play" => "继续",
        "close" => "关闭或取消",
        "retry" => "重试",
        "trash" => "移除记录",
        _ => "打开详情",
    };
    Button::new(id)
        .accessibility_label(label)
        .size(px(30.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(TINT)))
        .child(icon(symbol, 15., MUTED))
}
fn input_field(
    id: &'static str,
    state: &Entity<InputState>,
    symbol: Option<&'static str>,
) -> gpui_kit::base::ObservedElement<Stateful<Div>> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .min_w(px(0.))
        .h(px(44.))
        .px(px(12.))
        .bg(rgb(WHITE))
        .border_1()
        .border_color(rgb(LINE))
        .rounded(px(7.))
        .children(symbol.map(|name| icon(name, 16., MUTED)))
        .child(div().flex_1().min_w(px(0.)).child(Input::new(state)))
        .test_support()
}
fn panel() -> Div {
    div()
        .bg(rgb(WHITE))
        .border_1()
        .border_color(rgb(LINE))
        .rounded(px(12.))
}
fn pill(label: impl Into<SharedString>, color: u32, bg: u32) -> Div {
    text(label, 10., color)
        .px(px(8.))
        .py(px(4.))
        .bg(rgb(bg))
        .rounded(px(5.))
}
fn status_color(status: Status) -> u32 {
    match status {
        Status::Downloading | Status::Completed => ACCENT,
        Status::Merging => 0x6a70b3,
        Status::Failed => RED,
        Status::Paused => 0xa17d3c,
        _ => MUTED,
    }
}
fn progress_bar(progress: f32, color: u32) -> Div {
    div()
        .w_full()
        .h(px(4.))
        .rounded_full()
        .bg(rgb(0xecf0f1))
        .child(
            div()
                .h_full()
                .w(relative(progress))
                .rounded_full()
                .bg(rgb(color)),
        )
}
