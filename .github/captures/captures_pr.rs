//! Temporary: pictures for the pull requests, run on GitHub on the base and on each branch. Never part of a pull request.

use super::*;

fn folder() -> std::path::PathBuf {
    std::env::var("CAPTURES_PR").map(std::path::PathBuf::from).unwrap()
}

fn sharp(mut s: Session) -> Harness<'static, BimApp> {
    bimcraft_core::sheet::kept::HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1280.0, 800.0])
        .with_pixels_per_point(2.0)
        .with_max_steps(32)
        .with_step_dt(0.25)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    h.run();
    h
}

fn shot(h: &mut Harness<BimApp>, name: &str) {
    for _ in 0..40 {
        h.run();
        if h.state().settled() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    h.run();
    h.render().unwrap().save(folder().join(format!("{name}.png"))).unwrap();
}

fn note_down(name: &str, text: &str) {
    std::fs::write(folder().join(format!("{name}.txt")), text).unwrap();
}

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c}: {e}"))
}

fn has(h: &Harness<BimApp>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

/// A made-up wall base: three lines, a note and a dimension, in a drafting view at 1 : 10.
fn wall_base(s: &mut Session) -> (Id, Vec<Value>) {
    let view = run(s, "drafting_view", json!({"name": "Wall base", "scale": 10}))["id"].clone();
    run(s, "line_style", json!({"name": "A1 Outline - used", "pen": 5}));
    let line = |s: &mut Session, a: [f64; 2], b: [f64; 2]| {
        run(s, "detail_line", json!({"view": view, "style": "A1 Outline - used", "start": a, "end": b}))["id"].clone()
    };
    let foot = line(s, [0.0, 0.0], [600.0, 0.0]);
    let mut all = vec![view.clone(), foot.clone()];
    for (a, b) in [
        ([0.0, 0.0], [0.0, 200.0]),
        ([600.0, 0.0], [600.0, 200.0]),
        ([0.0, 200.0], [200.0, 200.0]),
        ([400.0, 200.0], [600.0, 200.0]),
        ([200.0, 200.0], [200.0, 600.0]),
        ([400.0, 200.0], [400.0, 600.0]),
    ] {
        all.push(line(s, a, b));
    }
    all.push(
        run(
            s,
            "text",
            json!({"view": view, "at": [720, 480], "text": "CONCRETE WALL", "leader": [400, 420], "leader_kind": "two_segment"}),
        )["id"]
            .clone(),
    );
    run(
        s,
        "dimension_type",
        json!({"name": "Base size", "tick": "diagonal", "tick_size": 2.0, "text_size": 2.5, "units": "mm", "decimals": 0}),
    );
    all.push(
        run(
            s,
            "dimension",
            json!({"view": view, "kind": "linear", "orient": "horizontal", "at": [300, -120], "type": "Base size",
        "refs": [{"id": foot, "point": "start"}, {"id": foot, "point": "end"}]}),
        )["id"]
            .clone(),
    );
    (view.as_u64().unwrap(), all)
}

#[test]
fn view_contents() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("details.bimc");
    let mut bank = Session::new();
    let (view, _) = wall_base(&mut bank);
    run(&mut bank, "save", json!({"path": path}));
    let mut h = sharp(bank);
    h.state_mut().open_sheet(Sheet::Drafting(view));
    shot(&mut h, "view-contents-source");
    let mut s = Session::new();
    let r = run(&mut s, "insert", json!({"path": path, "ids": [view]}));
    note_down("view-contents", &r.to_string());
    let here = r["ids"][view.to_string()].as_u64().unwrap();
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Drafting(here));
    shot(&mut h, "view-contents");
}

#[test]
fn dependencies() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("details.bimc");
    let mut bank = Session::new();
    let (view, all) = wall_base(&mut bank);
    for name in ["A2 Survey - unused", "A3 Demolition - unused", "A4 Planting - unused", "A5 Fence - unused"] {
        run(&mut bank, "line_style", json!({"name": name, "pen": 1, "color": [200, 60, 60]}));
    }
    run(&mut bank, "dimension_type", json!({"name": "Survey size - unused", "text_size": 5}));
    run(&mut bank, "text_type", json!({"name": "Survey lettering - unused", "like": "5mm"}));
    for name in ["Bench - unused", "Lamp post - unused", "Tree - unused"] {
        run(
            &mut bank,
            "family",
            json!({"name": name, "category": "annotation", "types": {"A": {}}, "symbols": [{"line": [[0, 0], [5, 5]]}]}),
        );
    }
    run(&mut bank, "save", json!({"path": path}));
    let mut s = Session::new();
    let r = run(&mut s, "insert", json!({"path": path, "ids": all}));
    note_down("dependencies", &serde_json::to_string_pretty(&r).unwrap());
    let here = r["ids"][view.to_string()].as_u64().unwrap();
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Drafting(here));
    h.run();
    press(&mut h, "Manage");
    annotation(&mut h, "Line Styles");
    shot(&mut h, "dependencies");
}

#[test]
fn offset() {
    let mut s = Session::new();
    let view = run(&mut s, "drafting_view", json!({"name": "Offset", "scale": 10}))["id"].as_u64().unwrap();
    run(
        &mut s,
        "dimension_type",
        json!({"name": "Edge size", "tick": "diagonal", "tick_size": 2.0, "font": "IBM Plex Sans", "text_size": 2.5,
        "text_offset": 0.8, "background": "transparent", "units": "mm", "decimals": 0}),
    );
    for (orient, a, b, at) in [("horizontal", [0, 0], [400, 0], [200, 100]), ("vertical", [560, 0], [560, 400], [660, 200])] {
        let line = run(&mut s, "detail_line", json!({"view": view, "start": a, "end": b}))["id"].clone();
        let id = run(
            &mut s,
            "dimension",
            json!({"view": view, "kind": "linear", "orient": orient, "at": at, "type": "Edge size",
            "refs": [{"id": line, "point": "start"}, {"id": line, "point": "end"}]}),
        )["id"]
            .clone();
        run(&mut s, "dimension_text", json!({"id": id, "below": "TEST"}));
    }
    run(&mut s, "export", json!({"view": "Offset", "format": "pdf", "path": folder().join("offset.pdf"), "overwrite": true}));
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Drafting(view));
    shot(&mut h, "offset");
}

#[test]
fn title_block() {
    let mut family: Value = serde_json::from_str(include_str!("../../../core/tests/fixtures/title_block.json")).unwrap();
    family.as_object_mut().unwrap().remove("options");
    family["parameters"].as_array_mut().unwrap().push(json!({"name": "Show list title", "kind": "yesno", "instance": true, "value": true}));
    let mut s = Session::new();
    run(&mut s, "family", family.clone());
    let sheet =
        run(&mut s, "sheet", json!({"number": "A-101", "name": "GROUND FLOOR", "title_block": "Test Title Block"}))["id"].as_u64().unwrap();
    let (id, _) = s.model.title_block_on(sheet).unwrap();
    run(&mut s, "modify", json!({"id": id, "params": {"Show list title": false}}));
    // The new version of the family: the parameter is gone, and a box for the key plan is added.
    family["parameters"].as_array_mut().unwrap().pop();
    let symbols = family["symbols"].as_array_mut().unwrap();
    symbols
        .push(json!({"style": "Wide Lines", "line": [["Sheet Width - 190", 60], ["Sheet Width - 190", 130], ["Sheet Width - 10", 130]]}));
    symbols.push(
        json!({"text": {"at": ["Sheet Width - 184", 116], "height": 7, "value": "NEW: KEY PLAN", "align": "left", "valign": "bottom"}}),
    );
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Paper(sheet));
    shot(&mut h, "title-block-start");
    h.state_mut().run("family", json!({"definition": family, "overwrite": "version"}));
    let said = h.state().status.text.to_string();
    note_down("title-block", &said);
    shot(&mut h, "title-block");
}

#[test]
fn weights() {
    let mut s = Session::new();
    let view = run(&mut s, "drafting_view", json!({"name": "Pen 4", "scale": 10}))["id"].as_u64().unwrap();
    run(&mut s, "line_style", json!({"name": "Pen 4", "pen": 4}));
    let line = run(&mut s, "detail_line", json!({"view": view, "style": "Pen 4", "start": [0, 0], "end": [400, 0]}))["id"].clone();
    run(&mut s, "dimension_type", json!({"name": "Pen 4", "line_pen": 4, "tick": "none", "text_size": 2.5, "units": "mm", "decimals": 0}));
    run(
        &mut s,
        "dimension",
        json!({"view": view, "kind": "linear", "orient": "horizontal", "at": [200, 90], "type": "Pen 4",
        "refs": [{"id": line, "point": "start"}, {"id": line, "point": "end"}]}),
    );
    let mut h = sharp(s);
    h.state_mut().open_sheet(Sheet::Drafting(view));
    h.run();
    if has(&h, "Annotation Line Weights") {
        pick(&mut h, Role::CheckBox, "Annotation Line Weights");
    }
    shot(&mut h, "weights-window");
}

#[test]
fn leaders() {
    let mut s = Session::new();
    s.script(&format!(
        "{BOX}\ntext {{\"text\": \"SEAL BOTH JOINTS\", \"at\": [3000, 3800], \"leader\": [1200, 1300], \"leader_kind\": \"two_segment\"}}"
    ))
    .unwrap();
    let mut h = sharp(s);
    let id = ids(&h, "text")[0];
    h.state_mut().selection = vec![id];
    h.run();
    if has(&h, "Add Leader") {
        press(&mut h, "Add Leader");
        click(&mut h, P2(5700.0, 1400.0));
    }
    shot(&mut h, "leaders-window");
}
