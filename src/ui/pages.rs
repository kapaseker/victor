use super::*;

impl Victor {
    pub(super) fn tasks_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let total = self.model.tasks.len();
        let running = self
            .model
            .tasks
            .iter()
            .filter(|t| t.status.running())
            .count();
        let completed = self
            .model
            .tasks
            .iter()
            .filter(|t| t.status == Status::Completed)
            .count();
        let completed_mb: f32 = self
            .model
            .tasks
            .iter()
            .filter(|t| t.status == Status::Completed)
            .map(|t| t.total_mb)
            .sum::<f32>()
            .abs();
        let mut stats = div().flex().gap(px(14.)).mb(px(26.));
        for (symbol, label, value, unit, note) in [
            (
                "download",
                "正在下载",
                running.to_string(),
                "个任务",
                format!("最大同时下载 {} 个", self.model.settings.concurrency),
            ),
            (
                "check",
                "已收入收藏",
                completed.to_string(),
                "个视频",
                format!("共 {:.0} MB 媒体内容", completed_mb),
            ),
            (
                "folder",
                "全部任务",
                total.to_string(),
                "条记录",
                "每一份喜欢，都有迹可循".into(),
            ),
        ] {
            stats = stats.child(
                panel()
                    .flex_1()
                    .px(px(20.))
                    .py(px(18.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(text(label, 11., MUTED))
                            .child(icon(symbol, 16., ACCENT)),
                    )
                    .child(
                        div()
                            .mt(px(10.))
                            .flex()
                            .items_baseline()
                            .gap(px(7.))
                            .child(text(value, 29., INK).font_weight(FontWeight::SEMIBOLD))
                            .child(text(unit, 10., MUTED)),
                    )
                    .child(text(note, 10., MUTED).mt(px(7.))),
            );
        }
        let mut tabs = div().flex().gap(px(20.)).items_center();
        for (i, filter) in Filter::ALL.into_iter().enumerate() {
            let count = self
                .model
                .tasks
                .iter()
                .filter(|t| filter.accepts(t))
                .count();
            let selected = self.filter == filter;
            tabs = tabs.child(
                Button::new(format!("filter-{i}"))
                    .accessibility_label(filter.label())
                    .h(px(42.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .border_b_2()
                    .border_color(rgb(if selected { ACCENT } else { WHITE }))
                    .cursor_pointer()
                    .child(
                        text(filter.label(), 12., if selected { ACCENT } else { MUTED })
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            }),
                    )
                    .child(
                        text(count.to_string(), 9., if selected { ACCENT } else { MUTED })
                            .px(px(5.))
                            .py(px(2.))
                            .rounded(px(4.))
                            .bg(rgb(if selected { TINT } else { BG })),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = filter;
                        cx.notify();
                    })),
            );
        }
        let query = self.search.read(cx).value().to_lowercase();
        let tasks: Vec<_> = self
            .model
            .tasks
            .iter()
            .filter(|t| {
                self.filter.accepts(t)
                    && (query.is_empty()
                        || t.title.to_lowercase().contains(&query)
                        || t.source.to_lowercase().contains(&query)
                        || t.author.to_lowercase().contains(&query))
            })
            .collect();
        let mut list = div().flex().flex_col();
        for task in &tasks {
            list = list.child(self.task_row(task, cx));
        }
        div()
            .child(stats)
            .child(
                panel()
                    .overflow_hidden()
                    .child(
                        div()
                            .px(px(22.))
                            .pt(px(10.))
                            .pb(px(1.))
                            .flex()
                            .justify_between()
                            .items_center()
                            .gap(px(12.))
                            .child(tabs)
                            .child(
                                input_field("search-tasks", &self.search, Some("search"))
                                    .w(px(220.))
                                    .h(px(32.)),
                            ),
                    )
                    .child(div().h(px(1.)).bg(rgb(LINE)))
                    .when(!tasks.is_empty(), |e| {
                        e.child(
                            div()
                                .px(px(22.))
                                .py(px(11.))
                                .bg(rgb(0xfafcfc))
                                .flex()
                                .items_center()
                                .child(text("视频 / 媒体信息", 10., MUTED).flex_1())
                                .child(text("下载状态", 10., MUTED).w(px(184.)))
                                .child(text("操作", 10., MUTED).w(px(94.)))
                                .child(div().w(px(20.))),
                        )
                    })
                    .child(list)
                    .when(tasks.is_empty(), |e| {
                        e.child(
                            div()
                                .h(px(310.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(px(60.))
                                        .bg(rgb(TINT))
                                        .rounded(px(18.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon(
                                            if query.is_empty() {
                                                "download"
                                            } else {
                                                "search"
                                            },
                                            27.,
                                            ACCENT,
                                        )),
                                )
                                .child(
                                    text(
                                        if query.is_empty() {
                                            "这里还没有任务"
                                        } else {
                                            "没有找到匹配的任务"
                                        },
                                        17.,
                                        INK,
                                    )
                                    .mt(px(20.))
                                    .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    text(
                                        if query.is_empty() && !self.model.is_prototype() {
                                            "下载引擎尚未接入，暂时无法创建任务。"
                                        } else if query.is_empty() {
                                            "复制一个喜欢的视频链接，开始你的第一份收藏。"
                                        } else {
                                            "换一个关键词，或清空搜索后再看看。"
                                        },
                                        11.,
                                        MUTED,
                                    )
                                    .mt(px(9.)),
                                )
                                .child(
                                    button(
                                        "empty-action",
                                        if query.is_empty() {
                                            "新建下载"
                                        } else {
                                            "清空搜索"
                                        },
                                        Some(if query.is_empty() { "plus" } else { "close" }),
                                        true,
                                    )
                                    .mt(px(22.))
                                    .on_click(cx.listener(
                                        move |this, _, w, cx| {
                                            if this.search.read(cx).value().is_empty() {
                                                this.navigate(Page::New, w, cx);
                                            } else {
                                                this.search
                                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                            }
                                        },
                                    )),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .mt(px(14.))
                    .child(text(format!("显示 {} 条任务", tasks.len()), 10., MUTED))
                    .child(text("点击任务查看详情与日志", 10., MUTED)),
            )
            .into_any_element()
    }

    fn task_row(&self, task: &Download, cx: &mut Context<Self>) -> AnyElement {
        let id = task.id;
        let color = status_color(task.status);
        let is_running = task.status == Status::Downloading;
        let mut operations = div()
            .w(px(94.))
            .flex_shrink_0()
            .flex()
            .gap(px(4.))
            .items_center();
        for action in task.actions() {
            let symbol = match action {
                TaskAction::Pause => "pause",
                TaskAction::Resume => "play",
                TaskAction::Cancel => "close",
                TaskAction::Retry => "retry",
                TaskAction::Remove => "trash",
            };
            operations = operations.child(
                icon_button(format!("task-{id}-{action:?}"), symbol)
                    .accessibility_label(action.label())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.act(id, action, cx);
                    })),
            );
        }
        let detail_label = match task.status {
            Status::Downloading => format!(
                "{:.1} MB/s · 剩余 {} 秒",
                task.total_mb * 0.006,
                ((1. - task.progress) / 0.006).ceil() as u32
            ),
            Status::Merging => "FFmpeg 正在合并媒体流".into(),
            Status::Queued => "下载位空闲后自动开始".into(),
            Status::Paused => "可以随时继续下载".into(),
            Status::Failed => "网络连接中断，请重试".into(),
            Status::Completed => "已保存到本地收藏".into(),
            Status::Cancelled => "已停止，可以重新下载".into(),
        };
        div()
            .id(format!("task-{id}"))
            .px(px(22.))
            .py(px(17.))
            .border_t_1()
            .border_color(rgb(LINE))
            .flex()
            .items_center()
            .gap(px(16.))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(0xfafcfc)))
            .child(
                div()
                    .relative()
                    .w(px(108.))
                    .h(px(65.))
                    .rounded(px(7.))
                    .overflow_hidden()
                    .flex_shrink_0()
                    .child(
                        img(format!("art/{}.png", task.art))
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    )
                    .child(
                        text(task.duration.clone(), 9., WHITE)
                            .absolute()
                            .bottom(px(4.))
                            .right(px(5.))
                            .px(px(4.))
                            .py(px(2.))
                            .rounded(px(3.))
                            .bg(rgba(0x142d3cbb)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        Button::new(format!("task-title-{id}"))
                            .accessibility_label(format!("查看详情：{}", task.title))
                            .w_full()
                            .justify_start()
                            .child(
                                text(task.title.clone(), 12., INK)
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate(),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.selected = Some(id);
                                cx.notify();
                            })),
                    )
                    .child(
                        text(format!("{}  ·  {}", task.source, task.author), 10., MUTED)
                            .mt(px(7.))
                            .truncate(),
                    )
                    .child(
                        div()
                            .mt(px(7.))
                            .flex()
                            .gap(px(7.))
                            .items_center()
                            .child(pill(task.quality.label(), MUTED, BG))
                            .child(text(task.size_label(), 9., MUTED)),
                    ),
            )
            .child(
                div()
                    .w(px(168.))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(text(task.status.label(), 11., color))
                            .when(is_running || task.status == Status::Paused, |e| {
                                e.child(text(format!("{:.0}%", task.progress * 100.), 10., MUTED))
                            }),
                    )
                    .child(progress_bar(task.progress, color).mt(px(9.)))
                    .child(
                        text(
                            detail_label,
                            9.,
                            if task.status == Status::Failed {
                                RED
                            } else {
                                MUTED
                            },
                        )
                        .mt(px(7.)),
                    ),
            )
            .child(operations)
            .child(icon("chevron", 14., MUTED))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = Some(id);
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn new_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let prototype = self.model.is_prototype();
        let ready = self.parse == ParseState::Ready;
        let loading = self.parse == ParseState::Loading;
        let mut steps = div().flex().items_center().gap(px(12.)).mb(px(24.));
        for (i, label) in ["粘贴链接", "选择下载内容", "加入收藏"]
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                steps = steps.child(div().w(px(44.)).h(px(1.)).bg(rgb(LINE)));
            }
            let active = i == 0 || ready && i == 1;
            steps = steps.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        text((i + 1).to_string(), 10., if active { WHITE } else { MUTED })
                            .size(px(22.))
                            .rounded_full()
                            .bg(rgb(if active { ACCENT } else { LINE }))
                            .flex()
                            .items_center()
                            .justify_center(),
                    )
                    .child(text(label, 11., if active { INK } else { MUTED })),
            );
        }
        let mut content = div().child(steps).child(
            panel()
                .p(px(24.))
                .child(section_title(
                    "link",
                    "视频链接",
                    if prototype {
                        "支持单个视频链接，先解析，再选择下载内容。"
                    } else {
                        "下载引擎尚未接入，暂时无法解析链接。"
                    },
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .mt(px(20.))
                        .child(input_field("video-url", &self.url, Some("link")).flex_1())
                        .child(
                            button(
                                "parse-link",
                                if loading {
                                    "解析中…"
                                } else {
                                    "解析链接"
                                },
                                None,
                                true,
                            )
                            .disabled(!prototype || loading)
                            .h(px(44.))
                            .w(px(102.))
                            .when(!prototype || loading, |e| e.opacity(0.65))
                            .on_click(cx.listener(|this, _, _, cx| this.parse_link(cx))),
                        ),
                )
                .when(prototype, |e| {
                    e.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .mt(px(12.))
                            .child(text("试试看", 10., MUTED))
                            .child(
                                Button::new("example-url")
                                    .accessibility_label("填入示例链接")
                                    .cursor_pointer()
                                    .child(text("填入示例链接", 10., ACCENT))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.url.update(cx, |s, cx| {
                                            s.set_value("https://example.com/watch?v=demo", w, cx)
                                        });
                                    })),
                            ),
                    )
                })
                .when(loading, |e| {
                    e.child(
                        div()
                            .mt(px(18.))
                            .p(px(14.))
                            .bg(rgb(TINT))
                            .rounded(px(7.))
                            .flex()
                            .gap(px(10.))
                            .items_center()
                            .child(icon("retry", 15., ACCENT))
                            .child(text("正在读取视频信息与可用格式…", 11., ACCENT)),
                    )
                })
                .when_some(
                    match &self.parse {
                        ParseState::Error(message) => Some(message.clone()),
                        _ => None,
                    },
                    |e, message| {
                        e.child(
                            div()
                                .mt(px(18.))
                                .p(px(14.))
                                .bg(rgb(0xfdf1ee))
                                .rounded(px(7.))
                                .flex()
                                .gap(px(10.))
                                .items_start()
                                .child(icon("alert", 17., RED))
                                .child(text(message, 11., RED).flex_1().line_height(px(20.))),
                        )
                    },
                ),
        );
        if ready {
            let mut formats = div().flex().gap(px(10.)).mt(px(18.));
            for (i, quality) in Quality::ALL.into_iter().enumerate() {
                formats = formats.child(
                    Button::new(format!("quality-{i}"))
                        .accessibility_label(quality.label())
                        .flex_col()
                        .items_start()
                        .line_height(relative(1.4))
                        .flex_1()
                        .p(px(14.))
                        .border_1()
                        .border_color(rgb(if self.quality == quality {
                            ACCENT
                        } else {
                            LINE
                        }))
                        .bg(rgb(if self.quality == quality { TINT } else { WHITE }))
                        .rounded(px(8.))
                        .cursor_pointer()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(quality.label(), 12., INK)
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(icon(
                                    if self.quality == quality {
                                        "check"
                                    } else if quality == Quality::Audio {
                                        "music"
                                    } else {
                                        "film"
                                    },
                                    15.,
                                    if self.quality == quality {
                                        ACCENT
                                    } else {
                                        MUTED
                                    },
                                )),
                        )
                        .child(text(quality.description(), 9., MUTED).mt(px(8.)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.quality = quality;
                            cx.notify();
                        })),
                );
            }
            content = content.child(
                panel()
                    .mt(px(18.))
                    .p(px(24.))
                    .child(
                        div()
                            .flex()
                            .gap(px(18.))
                            .items_center()
                            .child(img("art/0.png").w(px(154.)).h(px(87.)).rounded(px(8.)))
                            .child(
                                div()
                                    .flex_1()
                                    .child(div().flex().child(pill(
                                        "解析成功 · 演示内容",
                                        ACCENT,
                                        TINT,
                                    )))
                                    .child(
                                        text("山野之间，寻找生活的另一种节奏", 16., INK)
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .mt(px(10.)),
                                    )
                                    .child(
                                        text("山野来信  ·  18:42  ·  示例视频信息", 11., MUTED)
                                            .mt(px(8.)),
                                    ),
                            ),
                    )
                    .child(div().h(px(1.)).bg(rgb(LINE)).my(px(22.)))
                    .child(text("下载内容", 13., INK).font_weight(FontWeight::SEMIBOLD))
                    .child(formats)
                    .child(
                        text("保存到", 12., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .mt(px(24.)),
                    )
                    .child(
                        div()
                            .mt(px(10.))
                            .flex()
                            .gap(px(10.))
                            .child(
                                input_field("download-directory", &self.directory, Some("folder"))
                                    .flex_1(),
                            )
                            .child(
                                button("choose-directory", "选择目录", None, false)
                                    .h(px(44.))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.folder_picker = !this.folder_picker;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(self.folder_picker, |e| {
                        let mut folders = div().mt(px(8.)).flex().gap(px(8.));
                        for (i, path) in ["~/Downloads/Victor", "~/Videos", "~/Music"]
                            .into_iter()
                            .enumerate()
                        {
                            folders = folders.child(
                                button(format!("folder-{i}"), path, Some("folder"), false)
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.directory.update(cx, |s, cx| s.set_value(path, w, cx));
                                        this.folder_picker = false;
                                        cx.notify();
                                    })),
                            );
                        }
                        e.child(folders)
                    })
                    .child(
                        div()
                            .mt(px(24.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(text(
                                if self.quality == Quality::Audio {
                                    "M4A 音频 · 预计 26 MB"
                                } else {
                                    "MP4 视频 · 预计 486 MB"
                                },
                                11.,
                                MUTED,
                            ))
                            .child(
                                button("enqueue", "加入下载队列", Some("download"), true).on_click(
                                    cx.listener(|this, _, w, cx| this.add_download(w, cx)),
                                ),
                            ),
                    ),
            );
        } else if prototype && !loading && self.parse == ParseState::Idle {
            content = content.child(
                div()
                    .mt(px(44.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .size(px(76.))
                            .rounded(px(24.))
                            .bg(rgb(TINT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("film", 32., ACCENT)),
                    )
                    .child(
                        text("下一份收藏，从这里开始", 18., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .mt(px(22.)),
                    )
                    .child(
                        text("解析视频后，就可以选择画质、音频和保存位置。", 12., MUTED)
                            .mt(px(10.)),
                    )
                    .child(text("当前原型使用测试数据演示完整流程", 10., MUTED).mt(px(30.))),
            );
        }
        content.into_any_element()
    }

    pub(super) fn settings_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut qualities = div().flex().gap(px(8.)).mt(px(12.));
        for (i, quality) in Quality::ALL.into_iter().enumerate() {
            qualities = qualities.child(
                button(
                    format!("default-quality-{i}"),
                    quality.label(),
                    None,
                    self.settings_quality == quality,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_quality = quality;
                    cx.notify();
                })),
            );
        }
        let mut concurrency = div().flex().gap(px(8.));
        for number in 1..=4 {
            concurrency = concurrency.child(
                button(
                    format!("concurrency-{number}"),
                    number.to_string(),
                    None,
                    self.settings_concurrency == number,
                )
                .w(px(42.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_concurrency = number;
                    cx.notify();
                })),
            );
        }
        let prototype = self.model.is_prototype();
        let mut tools = panel().p(px(24.)).mt(px(20.)).child(section_title(
            "terminal",
            "下载引擎",
            if prototype {
                "工具状态为演示数据，用于预览未来的运行环境。"
            } else {
                "尚未检测本机工具版本。"
            },
        ));
        for (name, description, version) in [
            ("yt-dlp", "视频信息解析与下载", "2026.11.30"),
            ("FFmpeg", "音视频合并与格式处理", "8.0"),
        ] {
            tools = tools.child(
                div()
                    .mt(px(20.))
                    .pt(px(18.))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .size(px(40.))
                            .bg(rgb(BG))
                            .rounded(px(9.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(
                                if name == "yt-dlp" { "download" } else { "film" },
                                19.,
                                ACCENT,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(text(name, 13., INK).font_weight(FontWeight::SEMIBOLD))
                            .child(text(description, 10., MUTED).mt(px(6.))),
                    )
                    .when(prototype, |e| {
                        e.child(text(version, 11., MUTED))
                            .child(pill("就绪 · 模拟", ACCENT, TINT))
                    })
                    .when(!prototype, |e| e.child(pill("未接入", MUTED, BG))),
            );
        }
        div()
            .child(
                panel()
                    .p(px(24.))
                    .child(section_title(
                        "folder",
                        "下载偏好",
                        "作为新建任务的默认值，已有任务保持各自的下载配置。",
                    ))
                    .child(
                        text("默认保存目录", 12., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .mt(px(24.)),
                    )
                    .child(
                        input_field(
                            "settings-directory",
                            &self.settings_directory,
                            Some("folder"),
                        )
                        .mt(px(10.)),
                    )
                    .child(
                        text("默认下载画质", 12., INK)
                            .font_weight(FontWeight::MEDIUM)
                            .mt(px(24.)),
                    )
                    .child(qualities)
                    .child(
                        div()
                            .mt(px(24.))
                            .pt(px(22.))
                            .border_t_1()
                            .border_color(rgb(LINE))
                            .flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .child(
                                        text("最大同时下载数", 12., INK)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        text("超出数量的任务将在队列中等待", 10., MUTED).mt(px(7.)),
                                    ),
                            )
                            .child(concurrency),
                    )
                    .child(
                        div()
                            .mt(px(24.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(text("设置仅在本次运行中生效", 10., MUTED))
                            .child(
                                button("save-settings", "保存设置", Some("check"), true).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        let path = this
                                            .settings_directory
                                            .read(cx)
                                            .value()
                                            .trim()
                                            .to_string();
                                        if path.is_empty() {
                                            this.toast = Some("默认保存目录不能为空".into());
                                        } else {
                                            this.model.settings = Settings {
                                                directory: path,
                                                quality: this.settings_quality,
                                                concurrency: this.settings_concurrency,
                                            };
                                            this.toast =
                                                Some("下载偏好已保存，新任务将使用这些设置".into());
                                        }
                                        cx.notify();
                                    }),
                                ),
                            ),
                    ),
            )
            .child(tools)
            .child(
                div()
                    .mt(px(20.))
                    .px(px(4.))
                    .flex()
                    .gap(px(8.))
                    .items_center()
                    .child(icon("info", 13., MUTED))
                    .child(text(
                        if prototype {
                            "Victor 0.1 · GPUI 原型 · 重启后恢复初始数据"
                        } else {
                            "Victor 0.1 · GPUI"
                        },
                        10.,
                        MUTED,
                    )),
            )
            .into_any_element()
    }

    pub(super) fn detail(&self, task: &Download, cx: &mut Context<Self>) -> AnyElement {
        let id = task.id;
        let color = status_color(task.status);
        let mut info = div().flex().flex_col().gap(px(16.)).mt(px(24.));
        for (label, value) in [
            ("视频来源", format!("{} · {}", task.source, task.author)),
            (
                "时长 / 格式",
                format!(
                    "{} · {} · {}",
                    task.duration,
                    task.quality.label(),
                    task.quality.extension().to_uppercase()
                ),
            ),
            ("文件大小", task.size_label()),
            ("保存目录", task.directory.clone()),
            ("文件名称", task.filename()),
            ("原始链接", task.url.clone()),
        ] {
            info = info.child(
                div()
                    .child(text(label, 10., MUTED))
                    .child(text(value, 11., INK).mt(px(6.)).line_height(px(19.))),
            );
        }
        let mut logs = div()
            .mt(px(12.))
            .p(px(14.))
            .bg(rgb(BG))
            .rounded(px(8.))
            .flex()
            .flex_col()
            .gap(px(10.));
        for line in &task.logs {
            logs = logs.child(text(line.clone(), 10., MUTED).line_height(px(18.)));
        }
        let mut actions = div().flex().gap(px(8.)).mt(px(20.));
        for action in task.actions() {
            actions = actions.child(
                button(
                    format!("detail-{action:?}"),
                    action.label(),
                    None,
                    matches!(action, TaskAction::Resume | TaskAction::Retry),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.act(id, action, cx))),
            );
        }
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .justify_end()
            .bg(rgba(0x172e3d33))
            .child(
                div()
                    .id("drawer-backdrop")
                    .flex_1()
                    .h_full()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.selected = None;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .w(px(410.))
                    .h_full()
                    .flex_shrink_0()
                    .bg(rgb(WHITE))
                    .border_l_1()
                    .border_color(rgb(LINE))
                    .flex()
                    .flex_col()
                    .shadow_lg()
                    .child(
                        div()
                            .px(px(26.))
                            .py(px(20.))
                            .border_b_1()
                            .border_color(rgb(LINE))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(text("任务详情", 17., INK).font_weight(FontWeight::SEMIBOLD))
                            .child(icon_button("close-detail", "close").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.selected = None;
                                    cx.notify();
                                },
                            ))),
                    )
                    .child(
                        div()
                            .id("detail-scroll")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .p(px(26.))
                            .child(
                                img(format!("art/{}.png", task.art))
                                    .w_full()
                                    .h(px(170.))
                                    .object_fit(ObjectFit::Cover)
                                    .rounded(px(9.)),
                            )
                            .child(
                                text(task.title.clone(), 17., INK)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .mt(px(18.))
                                    .line_height(px(27.)),
                            )
                            .child(
                                div()
                                    .mt(px(16.))
                                    .flex()
                                    .justify_between()
                                    .child(pill(task.status.label(), color, BG))
                                    .child(text(
                                        format!("{:.0}%", task.progress * 100.),
                                        12.,
                                        color,
                                    )),
                            )
                            .child(progress_bar(task.progress, color).mt(px(12.)))
                            .child(actions)
                            .child(info)
                            .child(
                                text("任务日志", 12., INK)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .mt(px(28.)),
                            )
                            .child(logs)
                            .child(text("模拟流程 · 未创建真实媒体文件", 10., MUTED).mt(px(18.))),
                    ),
            )
            .into_any_element()
    }
}

fn section_title(symbol: &'static str, title: &'static str, description: &'static str) -> Div {
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(
            div()
                .size(px(34.))
                .bg(rgb(TINT))
                .rounded(px(9.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbol, 17., ACCENT)),
        )
        .child(
            div()
                .flex_1()
                .child(text(title, 15., INK).font_weight(FontWeight::SEMIBOLD))
                .child(
                    text(description, 11., MUTED)
                        .mt(px(7.))
                        .line_height(px(19.)),
                ),
        )
}
