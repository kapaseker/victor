//! In-memory prototype state. No download processes or filesystem writes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Queued,
    Downloading,
    Paused,
    Merging,
    Completed,
    Failed,
    Cancelled,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "等待中",
            Self::Downloading => "下载中",
            Self::Paused => "已暂停",
            Self::Merging => "合并中",
            Self::Completed => "已完成",
            Self::Failed => "下载失败",
            Self::Cancelled => "已取消",
        }
    }
    pub fn active(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Downloading | Self::Paused | Self::Merging
        )
    }
    pub fn running(self) -> bool {
        matches!(self, Self::Downloading | Self::Merging)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Completed,
    Failed,
}
impl Filter {
    pub const ALL: [Self; 4] = [Self::All, Self::Active, Self::Completed, Self::Failed];
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "全部任务",
            Self::Active => "进行中",
            Self::Completed => "已完成",
            Self::Failed => "失败",
        }
    }
    pub fn accepts(self, task: &Download) -> bool {
        match self {
            Self::All => true,
            Self::Active => task.status.active(),
            Self::Completed => task.status == Status::Completed,
            Self::Failed => task.status == Status::Failed,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Best,
    FullHd,
    Hd,
    Audio,
}
impl Quality {
    pub const ALL: [Self; 4] = [Self::Best, Self::FullHd, Self::Hd, Self::Audio];
    pub fn label(self) -> &'static str {
        match self {
            Self::Best => "最佳画质",
            Self::FullHd => "1080p",
            Self::Hd => "720p",
            Self::Audio => "仅音频",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Best => "原始分辨率 · MP4",
            Self::FullHd => "1920 × 1080 · MP4",
            Self::Hd => "1280 × 720 · MP4",
            Self::Audio => "原始音轨 · M4A",
        }
    }
    pub fn extension(self) -> &'static str {
        if self == Self::Audio { "m4a" } else { "mp4" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pause,
    Resume,
    Cancel,
    Retry,
    Remove,
}
impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pause => "暂停",
            Self::Resume => "继续",
            Self::Cancel => "取消",
            Self::Retry => "重试",
            Self::Remove => "移除记录",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Download {
    pub id: u64,
    pub title: String,
    pub author: String,
    pub url: String,
    pub source: String,
    pub duration: String,
    pub quality: Quality,
    pub directory: String,
    pub total_mb: f32,
    pub progress: f32,
    pub status: Status,
    pub art: usize,
    pub logs: Vec<String>,
    pub failure: Option<&'static str>,
    merge_ticks: u8,
}
impl Download {
    pub fn actions(&self) -> Vec<Action> {
        match self.status {
            Status::Downloading | Status::Queued => vec![Action::Pause, Action::Cancel],
            Status::Paused => vec![Action::Resume, Action::Cancel],
            Status::Merging => vec![Action::Cancel],
            Status::Failed | Status::Cancelled => vec![Action::Retry, Action::Remove],
            Status::Completed => vec![Action::Remove],
        }
    }
    pub fn filename(&self) -> String {
        format!("{}.{}", self.title, self.quality.extension())
    }
    pub fn size_label(&self) -> String {
        if self.status == Status::Completed {
            format!("{:.0} MB", self.total_mb)
        } else {
            format!(
                "{:.0} / {:.0} MB",
                self.total_mb * self.progress,
                self.total_mb
            )
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub directory: String,
    pub quality: Quality,
    pub concurrency: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            directory: "~/Downloads/Victor".into(),
            quality: Quality::FullHd,
            concurrency: 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Normal,
    Empty,
    Library,
    LongList,
    Search,
    NoMatch,
    Queue,
    Paused,
    Finishing,
    Merging,
    Completed,
    Cancelled,
    DownloadError,
    New,
    Example,
    Invalid,
    Parsing,
    ParseError,
    Ready,
    Audio,
    Folder,
    ActiveDetail,
    PausedDetail,
    AudioDetail,
    DoneDetail,
    FailedDetail,
    CancelConfirm,
    RemoveConfirm,
    Preferences,
    Music,
    Parallel,
    MissingPath,
}

impl Scenario {
    #[cfg(any(target_family = "wasm", test))]
    pub const ALL: &'static [(Self, &'static str, &'static str)] = &[
        (Self::Normal, "任务列表", "正常数据"),
        (Self::Empty, "任务列表", "空列表"),
        (Self::Library, "任务列表", "影音收藏"),
        (Self::LongList, "任务列表", "长列表"),
        (Self::Search, "任务列表", "搜索命中"),
        (Self::NoMatch, "任务列表", "搜索无结果"),
        (Self::Queue, "下载队列", "排队等待"),
        (Self::Paused, "下载队列", "全部暂停"),
        (Self::Finishing, "下载队列", "即将完成"),
        (Self::Merging, "下载队列", "合并中"),
        (Self::Completed, "下载队列", "全部完成"),
        (Self::Cancelled, "下载队列", "已取消"),
        (Self::DownloadError, "下载队列", "下载失败"),
        (Self::New, "新建下载", "待粘贴"),
        (Self::Example, "新建下载", "已填链接"),
        (Self::Invalid, "新建下载", "无效链接"),
        (Self::Parsing, "新建下载", "解析中"),
        (Self::ParseError, "新建下载", "解析失败"),
        (Self::Ready, "新建下载", "选择画质"),
        (Self::Audio, "新建下载", "仅音频"),
        (Self::Folder, "新建下载", "选择目录"),
        (Self::ActiveDetail, "任务详情", "下载中"),
        (Self::PausedDetail, "任务详情", "已暂停"),
        (Self::AudioDetail, "任务详情", "音频文件"),
        (Self::DoneDetail, "任务详情", "已完成"),
        (Self::FailedDetail, "任务详情", "失败日志"),
        (Self::CancelConfirm, "操作确认", "取消下载"),
        (Self::RemoveConfirm, "操作确认", "移除记录"),
        (Self::Preferences, "偏好设置", "当前设置"),
        (Self::Music, "偏好设置", "音频优先"),
        (Self::Parallel, "偏好设置", "四路并发"),
        (Self::MissingPath, "偏好设置", "目录为空"),
    ];
}

pub struct Model {
    pub tasks: Vec<Download>,
    pub settings: Settings,
    scenario: Option<Scenario>,
    pub simulation: bool,
    next_id: u64,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            tasks: vec![],
            settings: Settings::default(),
            scenario: None,
            simulation: false,
            next_id: 1,
        }
    }
}

pub fn validate_url(input: &str) -> Result<String, &'static str> {
    let parsed = url::Url::parse(input.trim())
        .map_err(|_| "请输入完整的视频链接，例如 https://example.com/watch?v=demo")?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("视频链接需要以 http:// 或 https:// 开头，并包含有效域名");
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("请使用不包含账号或密码的视频链接");
    }
    Ok(parsed.to_string())
}

impl Model {
    #[cfg(any(target_family = "wasm", test))]
    pub fn prototype() -> Self {
        let mut model = Self {
            simulation: true,
            scenario: Some(Scenario::Normal),
            ..Self::default()
        };
        model.reset(Scenario::Normal);
        model
    }

    pub fn scenario(&self) -> Option<Scenario> {
        self.scenario
    }

    pub fn is_prototype(&self) -> bool {
        self.scenario.is_some()
    }

    #[cfg(any(target_family = "wasm", test))]
    pub(crate) fn reset(&mut self, scenario: Scenario) {
        if !self.is_prototype() {
            return;
        }
        self.tasks.clear();
        self.scenario = Some(scenario);
        self.next_id = 1;
        if scenario == Scenario::Empty {
            return;
        }
        let fixtures = [
            (
                "山野之间，寻找生活的另一种节奏",
                "山野来信",
                "Bilibili",
                "18:42",
                0,
                Status::Downloading,
                0.64,
                486.,
            ),
            (
                "京都的清晨｜一场没有计划的旅行",
                "Between Places",
                "YouTube",
                "24:16",
                1,
                Status::Downloading,
                0.28,
                812.,
            ),
            (
                "雨天爵士 · 留一点时间给自己",
                "Sunday Radio",
                "YouTube",
                "52:08",
                2,
                Status::Paused,
                0.41,
                128.,
            ),
            (
                "从零开始，搭建自己的 Rust 工作流",
                "Code & Coffee",
                "Bilibili",
                "32:05",
                3,
                Status::Queued,
                0.,
                364.,
            ),
            (
                "海岸线以外，是更辽阔的世界",
                "慢慢走",
                "YouTube",
                "12:36",
                4,
                Status::Completed,
                1.,
                258.,
            ),
            (
                "一间书店，一座城市的记忆",
                "城市切片",
                "Bilibili",
                "15:24",
                5,
                Status::Failed,
                0.17,
                326.,
            ),
            (
                "黄昏时分，骑行穿过这座城",
                "Daily Motion",
                "YouTube",
                "08:52",
                1,
                Status::Completed,
                1.,
                192.,
            ),
        ];
        for (title, author, source, duration, art, status, progress, total_mb) in fixtures {
            let id = self.next_id;
            self.next_id += 1;
            self.tasks.push(Download {
                id,
                title: title.into(),
                author: author.into(),
                source: source.into(),
                url: format!("https://example.com/watch?v=victor-{id}"),
                duration: duration.into(),
                quality: if art == 2 {
                    Quality::Audio
                } else {
                    Quality::FullHd
                },
                directory: self.settings.directory.clone(),
                total_mb,
                progress,
                status,
                art,
                failure: (status == Status::Failed).then_some("网络连接中断，请重试"),
                logs: vec![
                    "[演示] 视频信息解析完成".into(),
                    if status == Status::Failed {
                        "[演示] 网络连接中断，可以重试".into()
                    } else {
                        format!("[演示] {}", status.label())
                    },
                ],
                merge_ticks: 0,
            });
        }
        use Scenario::*;
        match scenario {
            Library | LongList => {
                if scenario == Library {
                    self.tasks.clear();
                }
                let series = [
                    ("城市声音档案", "听见街巷", "07:42", Quality::Audio, 18.),
                    ("荒野摄影手记", "光影研究所", "43:26", Quality::Best, 2480.),
                    ("厨房里的科学", "慢食日记", "13:09", Quality::Hd, 185.),
                    (
                        "开源项目实战",
                        "Code & Coffee",
                        "58:40",
                        Quality::FullHd,
                        964.,
                    ),
                ];
                for episode in 1..=if scenario == Library { 2 } else { 10 } {
                    for (i, (name, author, duration, quality, size)) in series.iter().enumerate() {
                        let id = self.next_id;
                        self.next_id += 1;
                        self.tasks.push(Download {
                            id,
                            title: format!("{name} · 第 {episode:02} 集"),
                            author: author.to_string(),
                            source: if i % 2 == 0 { "Bilibili" } else { "YouTube" }.into(),
                            url: format!("https://example.com/watch?v=victor-{id}"),
                            duration: duration.to_string(),
                            quality: *quality,
                            directory: format!("{}/{name}", self.settings.directory),
                            total_mb: size + episode as f32,
                            progress: 1.,
                            status: Status::Completed,
                            art: (id % 6) as usize,
                            failure: None,
                            logs: vec!["[演示] 媒体文件已就绪".into()],
                            merge_ticks: 0,
                        });
                    }
                }
            }
            Queue | Paused | Finishing | Merging | Completed | Cancelled | DownloadError
            | AudioDetail => {
                if scenario == AudioDetail {
                    self.tasks.retain(|t| t.quality == Quality::Audio);
                }
                if matches!(scenario, Finishing | Merging) {
                    self.tasks.truncate(1);
                }
                if scenario == DownloadError {
                    self.tasks.truncate(3);
                }
                for (i, task) in self.tasks.iter_mut().enumerate() {
                    let partial = 0.12 + i as f32 * 0.11;
                    (task.status, task.progress) = match scenario {
                        Queue if i < self.settings.concurrency => (Status::Downloading, partial),
                        Queue => (Status::Queued, 0.),
                        Paused => (Status::Paused, partial),
                        Finishing => (Status::Downloading, 0.975),
                        Merging => (Status::Merging, 1.),
                        Completed | AudioDetail => (Status::Completed, 1.),
                        Cancelled => (Status::Cancelled, partial),
                        DownloadError => (Status::Failed, partial),
                        _ => unreachable!(),
                    };
                    task.logs.truncate(1);
                    let message = if scenario == DownloadError {
                        ["网络连接中断，请重试", "磁盘空间不足", "无法写入保存目录"][i]
                    } else {
                        task.status.label()
                    };
                    task.failure = (task.status == Status::Failed).then_some(message);
                    task.logs.push(format!("[演示] {message}"));
                }
            }
            _ => {}
        }
    }

    pub fn add(
        &mut self,
        url: &str,
        quality: Quality,
        directory: &str,
    ) -> Result<u64, &'static str> {
        if !self.is_prototype() {
            return Err("下载引擎尚未接入");
        }
        let url = validate_url(url)?;
        if directory.trim().is_empty() {
            return Err("请选择保存目录");
        }
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.insert(
            0,
            Download {
                id,
                title: "山野之间，寻找生活的另一种节奏 · 演示视频".into(),
                author: "山野来信".into(),
                source: "演示来源".into(),
                url,
                duration: "18:42".into(),
                quality,
                directory: directory.trim().into(),
                total_mb: if quality == Quality::Audio { 26. } else { 486. },
                progress: 0.,
                status: Status::Queued,
                art: 0,
                failure: None,
                logs: vec![
                    "[演示] 已解析链接并选择格式".into(),
                    "[演示] 已加入下载队列".into(),
                ],
                merge_ticks: 0,
            },
        );
        Ok(id)
    }

    pub fn act(&mut self, id: u64, action: Action) -> bool {
        if !self.is_prototype() {
            return false;
        }
        let Some(index) = self.tasks.iter().position(|t| t.id == id) else {
            return false;
        };
        if !self.tasks[index].actions().contains(&action) {
            return false;
        }
        if action == Action::Remove {
            self.tasks.remove(index);
            return true;
        }
        let task = &mut self.tasks[index];
        task.status = match action {
            Action::Pause => Status::Paused,
            Action::Resume => Status::Queued,
            Action::Cancel => Status::Cancelled,
            Action::Retry => {
                task.progress = 0.;
                task.merge_ticks = 0;
                task.failure = None;
                Status::Queued
            }
            Action::Remove => unreachable!(),
        };
        task.logs.push(format!(
            "[演示] {} → {}",
            action.label(),
            task.status.label()
        ));
        true
    }

    pub fn tick(&mut self) {
        if !self.is_prototype() || !self.simulation {
            return;
        }
        let mut running = self.tasks.iter().filter(|t| t.status.running()).count();
        for task in &mut self.tasks {
            if task.status == Status::Queued && running < self.settings.concurrency {
                task.status = Status::Downloading;
                task.logs.push("[演示] 获得空闲下载位，开始下载".into());
                running += 1;
            }
            match task.status {
                Status::Downloading => {
                    task.progress = (task.progress + 0.006).min(1.);
                    if task.progress >= 1. {
                        task.status = Status::Merging;
                        task.logs.push("[演示] 下载完成，正在合并媒体流".into());
                    }
                }
                Status::Merging => {
                    task.merge_ticks += 1;
                    if task.merge_ticks >= 4 {
                        task.status = Status::Completed;
                        task.logs.push("[演示] 媒体文件已就绪".into());
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_directory_are_validated_before_adding() {
        let mut m = Model::prototype();
        let count = m.tasks.len();
        for bad in [
            "",
            "abc",
            "file:///tmp/movie",
            "https://",
            "https://user:secret@example.com",
        ] {
            assert!(m.add(bad, Quality::Hd, "~/Videos").is_err());
        }
        assert!(m.add("https://example.com", Quality::Hd, "  ").is_err());
        assert_eq!(m.tasks.len(), count);
        let id = m
            .add(" https://example.com/video ", Quality::Audio, "~/Music")
            .unwrap();
        let t = m.tasks.iter().find(|t| t.id == id).unwrap();
        assert!(t.filename().ends_with(".m4a"));
        assert_eq!(t.status, Status::Queued);
    }

    #[test]
    fn pause_resume_cancel_retry_and_remove_follow_state_rules() {
        let mut m = Model::prototype();
        let id = m.tasks[0].id;
        assert!(m.act(id, Action::Pause));
        let p = m.tasks[0].progress;
        m.tick();
        assert_eq!(m.tasks[0].progress, p);
        assert!(m.act(id, Action::Resume));
        assert!(m.act(id, Action::Cancel));
        assert!(!m.act(id, Action::Pause));
        assert!(m.act(id, Action::Retry));
        assert_eq!(m.tasks[0].progress, 0.);
        assert!(!m.act(id, Action::Remove));
        assert!(m.act(id, Action::Cancel));
        assert!(m.act(id, Action::Remove));
        assert!(!m.tasks.iter().any(|t| t.id == id));
    }

    #[test]
    fn concurrency_queue_merge_and_completion() {
        let mut m = Model::prototype();
        m.reset(Scenario::Empty);
        m.settings.concurrency = 1;
        for _ in 0..2 {
            m.add("https://example.com", Quality::Hd, "~/Videos")
                .unwrap();
        }
        m.tick();
        assert_eq!(m.tasks.iter().filter(|t| t.status.running()).count(), 1);
        assert_eq!(
            m.tasks
                .iter()
                .filter(|t| t.status == Status::Queued)
                .count(),
            1
        );
        m.tasks[0].progress = 0.999;
        m.tick();
        assert_eq!(m.tasks[0].status, Status::Merging);
        for _ in 0..4 {
            m.tick();
        }
        assert_eq!(m.tasks[0].status, Status::Completed);
        m.tick();
        assert_eq!(m.tasks[1].status, Status::Downloading);
        assert!(Filter::Completed.accepts(&m.tasks[0]));
        assert!(!Filter::Active.accepts(&m.tasks[0]));
    }
}
