use super::{Page, ParseState, Victor, register_fonts};
use crate::model::{Quality, Scenario, Status};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, Entity, TestAppContext, WindowBounds, WindowOptions,
    point, px, size,
};
use std::time::Duration;

fn open(cx: &mut TestAppContext, prototype: bool) -> (AnyWindowHandle, Entity<Victor>) {
    cx.update(|cx| {
        register_fonts(cx);
        gpui_kit::init(cx);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(1280.), px(900.)),
                ))),
                ..Default::default()
            },
            cx,
            move |w, cx| {
                cx.new(|cx| {
                    if prototype {
                        Victor::prototype(w, cx)
                    } else {
                        Victor::new(w, cx)
                    }
                })
            },
        )
        .unwrap()
    })
}

#[gpui_kit::test]
fn task_actions_and_navigation_are_wired(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, true);
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        w.click("task-1-Pause", cx);
        assert_eq!(view.read(cx).model.tasks[0].status, Status::Paused);
        w.click("task-1-Resume", cx);
        assert_eq!(view.read(cx).model.tasks[0].status, Status::Queued);
        w.click("task-1-Cancel", cx);
        assert!(view.read(cx).confirm.is_some());
        w.click("nav-开始", cx);
        assert!(view.read(cx).page == Page::Tasks);
        w.click("confirm-dismiss", cx);
        assert_eq!(view.read(cx).model.tasks[0].status, Status::Queued);
        w.click("task-1-Cancel", cx);
        w.click("confirm-action", cx);
        assert_eq!(view.read(cx).model.tasks[0].status, Status::Cancelled);
        w.click("task-1-Retry", cx);
        assert_eq!(view.read(cx).model.tasks[0].status, Status::Queued);
        w.click("nav-开始", cx);
        assert!(view.read(cx).page == Page::New);
        w.render_frame(cx);
        assert!(w.try_find("example-url").is_none());
        w.click("video-url", cx);
        w.input("https://example.com/watch?v=test", cx);
        assert_eq!(
            view.read(cx).url.read(cx).value().as_str(),
            "https://example.com/watch?v=test"
        );
        w.click("parse-link", cx);
        assert!(view.read(cx).parse == ParseState::Loading);
    })
    .unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(1000));
    cx.run_until_parked();
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        assert_eq!(view.read(cx).parse, ParseState::Ready);
        w.click("quality-3", cx);
        w.click("enqueue", cx);
        assert!(view.read(cx).page == Page::Tasks);
        assert_eq!(view.read(cx).model.tasks[0].quality, Quality::Audio);
        assert_eq!(view.read(cx).model.tasks.len(), 8);
    })
    .unwrap();
}

#[gpui_kit::test]
fn settings_apply_to_new_tasks_and_error_scenario_is_recoverable(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, true);
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        w.click("nav-偏好", cx);
        w.click("default-quality-2", cx);
        w.click("concurrency-1", cx);
        w.click("save-settings", cx);
        assert_eq!(view.read(cx).model.settings.quality, Quality::Hd);
        assert_eq!(view.read(cx).model.settings.concurrency, 1);
        w.click("nav-开始", cx);
        assert_eq!(view.read(cx).quality, Quality::Hd);
        view.update(cx, |v, cx| v.scenario(Scenario::ParseError, w, cx));
        w.render_frame(cx);
        w.click("parse-link", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(1000));
    cx.run_until_parked();
    cx.update_window(handle, |_, w, cx| {
        assert!(matches!(view.read(cx).parse, ParseState::Error(_)));
        view.update(cx, |v, cx| v.scenario(Scenario::Empty, w, cx));
        w.render_frame(cx);
        assert!(view.read(cx).model.tasks.is_empty());
        assert!(w.find("empty-action").visible());
        w.click("empty-action", cx);
        assert!(view.read(cx).page == Page::New);
    })
    .unwrap();
}

#[gpui_kit::test]
fn app_starts_empty_and_cannot_simulate_downloads(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, false);
    cx.update_window(handle, |_, w, cx| {
        w.render_frame(cx);
        assert!(view.read(cx)._ticker.is_none());
        assert!(w.find("empty-action").visible());
        assert!(w.try_find("demo-toggle").is_none());
        w.click("empty-action", cx);
        w.render_frame(cx);
        assert!(w.try_find("example-url").is_none());
        w.click("video-url", cx);
        w.input("https://example.com/video", cx);
        view.update(cx, |v, cx| {
            v.parse_link(cx);
            assert_eq!(v.parse, ParseState::Idle);
            v.model.reset(Scenario::Normal);
            assert!(
                v.model
                    .add("https://example.com/video", Quality::Hd, "~/Videos")
                    .is_err()
            );
            assert!(v.model.tasks.is_empty());
        });
    })
    .unwrap();
}

#[gpui_kit::test]
fn preview_presets_open_directly_and_clear_previous_state(cx: &mut TestAppContext) {
    let (handle, view) = open(cx, true);
    cx.update_window(handle, |_, w, cx| {
        for &(scenario, _, _) in Scenario::ALL {
            view.update(cx, |v, cx| v.scenario(scenario, w, cx));
            w.render_frame(cx);
            let v = view.read(cx);
            assert_eq!(v.model.scenario(), Some(scenario));
            assert_eq!(v.folder_picker, scenario == Scenario::Folder);
            assert_eq!(
                v.confirm.is_some(),
                matches!(scenario, Scenario::CancelConfirm | Scenario::RemoveConfirm)
            );
            assert_eq!(
                v.selected.is_some(),
                matches!(
                    scenario,
                    Scenario::ActiveDetail
                        | Scenario::PausedDetail
                        | Scenario::AudioDetail
                        | Scenario::DoneDetail
                        | Scenario::FailedDetail
                )
            );
            match scenario {
                Scenario::LongList => assert_eq!(v.model.tasks.len(), 47),
                Scenario::DownloadError => {
                    assert!(v.model.tasks.iter().all(|t| t.failure.is_some()))
                }
                Scenario::Invalid | Scenario::ParseError => {
                    assert!(matches!(v.parse, ParseState::Error(_)))
                }
                Scenario::Parsing => assert_eq!(v.parse, ParseState::Loading),
                Scenario::Audio => {
                    assert_eq!(v.parse, ParseState::Ready);
                    assert_eq!(v.quality, Quality::Audio);
                }
                Scenario::Parallel => {
                    assert_eq!(v.settings_concurrency, 4);
                    assert_eq!(v.model.settings.concurrency, 2);
                }
                _ => {}
            }
        }
        view.update(cx, |v, cx| v.scenario(Scenario::Normal, w, cx));
    })
    .unwrap();
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    cx.update_window(handle, |_, _, cx| {
        let v = view.read(cx);
        assert_eq!(v.parse, ParseState::Idle);
        assert!(v.toast.is_none());
        assert!(v.page == Page::Tasks);
    })
    .unwrap();
}
