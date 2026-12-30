//! Temporary: views side by side in a small project, on the base and on the branch. Never part of a pull request.
use super::*;
use std::time::{Duration, Instant};

fn rss() -> f64 {
    let s = std::fs::read_to_string("/proc/self/statm").unwrap();
    s.split_whitespace().nth(1).unwrap().parse::<f64>().unwrap() * 4096.0 / 1e6
}

/// One layout: the frames of a zoom in the active view, and whether the window comes to rest after it.
fn measure(name: &str, open: &dyn Fn(&BimApp) -> Vec<Sheet>, out: &std::path::Path) -> String {
    let mut s = Session::new();
    s.script(SAMPLE).unwrap();
    for x in [2000, 5000, 8000] {
        s.execute("section", &json!({"start": [x, -2000], "end": [x, 14000]})).unwrap();
    }
    s.mark_saved();
    let mut app = BimApp::new(s);
    app.orbit.in_background = true;
    let sheets = open(&app);
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1600.0, 1000.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    let pause = |h: &mut Harness<BimApp>, frames: usize| {
        for _ in 0..frames {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    // The active view is the last opened; the others are opened first, as a user does.
    let own: Vec<Sheet> = h.state().views.clone();
    for sheet in &sheets {
        h.state_mut().open_sheet(*sheet);
        pause(&mut h, 60);
    }
    for sheet in own.into_iter().filter(|s| !sheets.contains(s)) {
        h.state_mut().close_view(sheet);
    }
    if sheets.len() > 1 {
        h.state_mut().tile_views();
    }
    pause(&mut h, 200);
    let at = h.state().view_rect.center();
    h.hover_at(at);
    let mut ms = Vec::new();
    for i in 0..60 {
        h.event(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, if i % 20 < 10 { 25.0 } else { -25.0 }),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        let start = Instant::now();
        h.step();
        ms.push(start.elapsed().as_secs_f64() * 1000.0);
        std::thread::sleep(Duration::from_millis(3));
    }
    // Left alone for three seconds, then two more: how many of those last frames still ask for another at once.
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        pause(&mut h, 1);
    }
    let (mut asked, mut rest) = (0, Vec::new());
    for _ in 0..100 {
        let start = Instant::now();
        h.step();
        rest.push(start.elapsed().as_secs_f64() * 1000.0);
        asked += usize::from(h.ctx.has_requested_repaint());
        std::thread::sleep(Duration::from_millis(5));
    }
    if let Ok(image) = h.render() {
        image.save(out.join(format!("{name}.png"))).unwrap();
    }
    ms.sort_by(f64::total_cmp);
    rest.sort_by(f64::total_cmp);
    format!("{name}\t{}\t{:.1}\t{:.1}\t{:.1}\t{asked}\t{:.0}\n", sheets.len(), ms[30], ms[57], rest[50], rss())
}

#[test]
fn tile_speed() {
    let Some(out) = std::env::var_os("TILE_BENCH").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&out).unwrap();
    let level = |a: &BimApp, i: usize| Sheet::Plan(a.session.model.levels()[i].0);
    let cut = |a: &BimApp, i: usize| {
        let of = |(id, e): (&Id, &Element)| matches!(e, Element::Section(_)).then_some(Sheet::Section(*id));
        a.session.model.elements.iter().filter_map(of).collect::<Vec<_>>().into_iter().rev().nth(i).unwrap()
    };
    let only = std::env::var("TILE_ONLY").unwrap();
    let said = match only.as_str() {
        "1-plan" => measure(&only, &|a| vec![level(a, 0)], &out),
        "2-plans" => measure(&only, &|a| vec![level(a, 1), level(a, 0)], &out),
        "2-plan-3d" => measure(&only, &|a| vec![Sheet::View3D, level(a, 0)], &out),
        "2-3d-plan" => measure(&only, &|a| vec![level(a, 0), Sheet::View3D], &out),
        "2-sections" => measure(&only, &|a| vec![cut(a, 0), cut(a, 1)], &out),
        "3-plan-3d-section" => measure(&only, &|a| vec![Sheet::View3D, cut(a, 0), level(a, 0)], &out),
        "5-plan-3d-sections" => measure(&only, &|a| vec![Sheet::View3D, cut(a, 0), cut(a, 1), cut(a, 2), level(a, 0)], &out),
        o => panic!("{o}"),
    };
    print!("RESULT\t{said}");
}
