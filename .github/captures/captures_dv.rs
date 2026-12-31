//! Temporary: pictures and times for the pull requests, made on GitHub on the base and on each branch. Never part of a pull request.
//! Every drawing is made up.
use std::sync::Arc;
use std::time::Instant;

use super::*;
use crate::editor::select_box::{How, Picked};

fn folder() -> std::path::PathBuf {
    std::env::var("CAPTURES_PR").map(std::path::PathBuf::from).unwrap()
}

fn note_down(name: &str, text: &str) {
    std::fs::write(folder().join(format!("{name}.txt")), text).unwrap();
}

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c}: {e}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().or_else(|| v["ids"][0].as_u64()).unwrap()
}

fn sharp(mut s: Session) -> Harness<'static, BimApp> {
    bimcraft_core::sheet::kept::HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1360.0, 850.0])
        .with_pixels_per_point(2.0)
        .with_max_steps(32)
        .with_step_dt(0.25)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    h.run();
    h
}

fn shot(h: &mut Harness<BimApp>, name: &str) {
    for _ in 0..60 {
        h.run();
        if h.state().settled() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    h.run();
    h.render().unwrap().save(folder().join(format!("{name}.png"))).unwrap();
}

fn export(s: &mut Session, view: Value, name: &str, region: Value) {
    let path = folder().join(format!("{name}.png"));
    run(s, "export", json!({"view": view, "format": "png", "path": path, "overwrite": true, "page": {"dpi": 400, "region": region}}));
}

fn drafting(s: &mut Session, name: &str, number: &str, lines: &[[[f64; 2]; 2]]) -> u64 {
    let view = id(&run(s, "drafting_view", json!({"name": name, "number": number, "scale": 10, "crop": [[-400, -240], [400, 240]]})));
    for [a, b] in lines {
        run(s, "detail_line", json!({"view": view, "style": "Example", "start": a, "end": b}));
    }
    view
}

/// Two details side by side, their crops 6 mm apart on the sheet; the left one's line ends at an upright mark.
#[test]
fn dv13() {
    let mut s = Session::new();
    run(&mut s, "line_style", json!({"name": "Example", "pen": 6}));
    let left = drafting(&mut s, "Left detail", "D-1", &[[[-380., 0.], [380., 0.]], [[380., -60.], [380., 60.]]]);
    let right = drafting(&mut s, "Right detail", "D-2", &[[[-380., -200.], [380., 200.]]]);
    run(&mut s, "sheet", json!({"number": "A-1", "name": "Details", "title_block": "none"}));
    for (view, x) in [(left, 100), (right, 186)] {
        run(&mut s, "place", json!({"sheet": "A-1", "view": view, "at": [x, 150], "title_visible": false}));
    }
    export(&mut s, json!("A-1"), "dv13-sheet", json!([54, 122, 232, 178]));
    run(&mut s, "export", json!({"view": "A-1", "format": "pdf", "path": folder().join("dv13.pdf"), "overwrite": true}));
}

/// Two details numbered on their sheet, and a plan whose callouts open them.
#[test]
fn dv11() {
    let mut s = Session::new();
    run(&mut s, "line_style", json!({"name": "Example", "pen": 6}));
    let eave = [
        [[-300., 0.], [300., 0.]],
        [[-300., 0.], [-300., -180.]],
        [[-300., -180.], [-200., -180.]],
        [[-200., -180.], [-200., -60.]],
        [[-200., -60.], [300., 140.]],
        [[300., 0.], [300., 140.]],
    ];
    let sill = [
        [[-200., -200.], [-200., 40.]],
        [[200., -200.], [200., 40.]],
        [[-260., 40.], [240., 40.]],
        [[-260., 40.], [-260., 80.]],
        [[-260., 80.], [240., 120.]],
        [[240., 40.], [240., 120.]],
    ];
    let views = [drafting(&mut s, "Eave", "DR-07", &eave), drafting(&mut s, "Window sill", "DR-12", &sill)];
    run(&mut s, "wall", json!({"points": [[0, 0], [8000, 0], [8000, 5000], [0, 5000]], "closed": true}));
    for (view, at) in views.iter().zip([[0., 5000.], [8000., 2500.]]) {
        let [x, y] = at;
        run(&mut s, "detail_view", json!({"parent": "Level 1", "region": [[x - 500., y - 500.], [x + 500., y + 500.]], "drafting": view}));
    }
    run(&mut s, "sheet", json!({"number": "A301", "name": "Details", "title_block": "none"}));
    let mut said = String::new();
    let mut ports = Vec::new();
    for (k, view) in views.iter().enumerate() {
        let mut p = json!({"sheet": "A301", "view": view, "at": [80 + 100 * k, 150], "detail_number": k + 1});
        let done = s.execute("place", &p);
        ports.push(id(&done.unwrap_or_else(|e| {
            said = format!("{said}{e}\n");
            p.as_object_mut().unwrap().remove("detail_number");
            run(&mut s, "place", p.clone())
        })));
    }
    note_down("dv11", &said);
    export(&mut s, json!("A301"), "dv11-sheet", json!([30, 105, 232, 185]));
    run(
        &mut s,
        "export",
        json!({"view": "Level 1", "format": "png", "path": folder().join("dv11-plan.png"), "overwrite": true, "page": {"dpi": 300}}),
    );
    let sheet = s.model.sheet_numbered("A301").unwrap();
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Paper(sheet));
    h.run();
    h.state_mut().selection = vec![ports[0]];
    h.run();
    if h.query_all_by_label("Detail Number").next().is_some() {
        h.get_by_label("Detail Number").scroll_to_me();
    }
    shot(&mut h, "dv11-window");
}

/// A profile drawn as 230 short lines, and 20 that touch nothing.
#[test]
fn dv07() {
    let mut s = Session::new();
    let at = |i: usize| {
        let a = i as f64 / 230.0 * std::f64::consts::TAU;
        let r = 30.0 + 5.0 * (6.0 * a).cos();
        [(r * a.cos() * 1e6).round() / 1e6, (r * a.sin() * 1e6).round() / 1e6]
    };
    let mut lines: Vec<Value> = (0..230).map(|i| json!({"line": [at(i), at((i + 1) % 230)]})).collect();
    lines.extend((0..20).map(|i| {
        let a = f64::from(i) / 20.0 * std::f64::consts::TAU;
        json!({"line": [[8.0 * a.cos(), 8.0 * a.sin()], [18.0 * a.cos(), 18.0 * a.sin()]]})
    }));
    run(&mut s, "family", json!({"name": "Rosette", "category": "annotation", "types": {"A": {}}, "symbols": lines}));
    let mut h = sharp(s);
    h.state_mut().edit_family("Rosette");
    h.run();
    let all: Vec<Picked> = (0..250).map(Picked::Symbol).collect();
    h.state_mut().active_family_mut().unwrap().selection.apply(&all, How::Replace);
    shot(&mut h, "dv07-selected");
    if h.query_all_by_role_and_label(Role::Button, "Join into Polyline").next().is_some() {
        h.get_by_role_and_label(Role::Button, "Join into Polyline").click();
        shot(&mut h, "dv07-joined");
    }
}

/// How long an insert of 90,000 detail lines in 90 drafting views takes, by its ids and as a whole file, and of as many again.
#[test]
fn dv08() {
    let mut s = Session::new();
    let mut ids = Vec::new();
    for v in 0..90 {
        let view = id(&run(&mut s, "drafting_view", json!({"name": format!("Bank {v}"), "scale": 10})));
        let line = id(&run(&mut s, "detail_line", json!({"view": view, "start": [0, 0], "end": [100, 0]})));
        ids.extend([view, line]);
        let like = s.model.elements.get(line).unwrap().clone();
        let m = Arc::make_mut(&mut s.model);
        ids.extend((1..1000).map(|_| m.insert(like.clone())));
    }
    let path = std::env::temp_dir().join("bimcraft-bank.bimc");
    run(&mut s, "save", json!({"path": path}));
    let mut said = format!("{} elements\n", ids.len());
    for (what, p) in [
        ("10,001 ids", json!({"path": path, "ids": &ids[..10_001]})),
        ("every id", json!({"path": path, "ids": ids})),
        ("the whole file", json!({"path": path})),
    ] {
        let mut to = Session::new();
        let before = to.model.elements.len();
        for turn in ["once", "again, as copies"] {
            let t = Instant::now();
            match to.execute("insert", &p) {
                Ok(r) => {
                    said += &format!("{what}, {turn}: {} in {:.1} s\n", r["ids"].as_object().unwrap().len(), t.elapsed().as_secs_f64())
                }
                Err(e) => said += &format!("{what}, {turn}: {e}\n"),
            }
        }
        while to.model.elements.len() > before {
            run(&mut to, "undo", json!({}));
            said += &format!("  undone: {} elements\n", to.model.elements.len());
        }
    }
    println!("{said}");
    note_down("dv08", &said);
}
