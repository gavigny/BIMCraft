//! Temporary: a plan's tags zoomed in on, in the window, on the base and on the branch. Never part of a pull request.
use super::*;

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c}: {e}"))
}

fn made(v: &Value) -> Id {
    v["ids"][0].as_u64().or(v["id"].as_u64()).unwrap()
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
    let folder = std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap());
    h.render().unwrap().save(folder.join(format!("{name}.png"))).unwrap();
}

#[test]
fn zoom() {
    let mut s = Session::new();
    let level = s.model.levels()[0].0;
    run(&mut s, "scale", json!({"view": level, "scale": 48}));
    run(&mut s, "wall", json!({"points": [[0, 0], [6000, 0], [6000, 4200], [0, 4200]], "closed": true, "type": "Exterior - 300mm"}));
    let beam = made(&run(&mut s, "beam", json!({"points": [[0, 2000], [6000, 2000]], "level": level, "offset": 300, "justify": "bottom"})));
    let column = made(&run(&mut s, "structural_column", json!({"at": [3000, 3300], "level": level, "height": 3000})));
    // The posts under the beam's ends, 200 mm square, and what its tag draws of them: a square of 200 mm at 1 : 48 about each end.
    for x in [100.0, 5900.0] {
        run(&mut s, "structural_column", json!({"at": [x, 2000], "level": level, "height": 3000}));
    }
    let (end, half) = (2900.0 / 48.0, 100.0 / 48.0);
    let post = |x: f64| json!({"line": [[x - half, -half], [x + half, -half], [x + half, half], [x - half, half], [x - half, -half]]});
    for (name, of, mark, symbols) in [
        ("Beam Span", "beam", beam, json!([{"line": [[-62.5, 0], [62.5, 0]]}, post(-end), post(end), {"text": {"at": [0, 2.5], "height": 2.4, "value": "BEAM A"}}])),
        ("Column Mark", "structuralcolumn", column, json!([{"text": {"at": [0, 5], "height": 2.4, "value": "C7"}}])),
    ] {
        run(&mut s, "family", json!({"name": name, "category": "annotation", "types": {"Standard": {}}, "symbols": symbols}));
        run(&mut s, "tag_type", json!({"name": name, "of": of, "family": name, "position": "centered"}));
        run(&mut s, "tag", json!({"ids": [mark], "type": name}));
    }
    // The beam tag's last letter, 2.4 mm tall on paper: about 14 mm of paper right of its middle, 2.5 up.
    let letter = P2(3000.0 + 5.4 * 48.0, 2000.0 + 2.5 * 48.0);
    bimcraft_core::sheet::kept::HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1280.0, 800.0])
        .with_max_steps(32)
        .with_step_dt(0.25)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    h.run();
    h.state_mut().open_sheet(Sheet::Plan(level));
    h.run();
    let mut said = String::new();
    for (name, at, scale) in [
        ("1-plan", P2(3000.0, 2100.0), 0.12),
        ("2-tag", P2(3000.0, 2060.0), 1.0),
        ("3-word", P2(3000.0, 2060.0), 2.5),
        ("4-letter", letter, 7.0),
        ("5-post", P2(5900.0, 2000.0), 1.0),
        ("5-post-near", P2(5900.0, 2000.0), 2.5),
        ("5-post-nearer", P2(5900.0, 2000.0), 7.0),
        ("6-column", P2(3000.0, 3420.0), 3.0),
        ("7-far", P2(3000.0, 2100.0), 0.004),
    ] {
        let now = h.state().canvas.current_view(level).unwrap().scale;
        h.state_mut().canvas.centre(level, at);
        h.state_mut().canvas.zoom(level, scale / now);
        shot(&mut h, name);
        // Frames as it is panned a little each time.
        let mut ms = Vec::new();
        for i in 0..15 {
            h.state_mut().canvas.centre(level, P2(at.0 + f64::from(i % 3) / scale, at.1));
            let start = std::time::Instant::now();
            h.step();
            h.render().unwrap();
            ms.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        ms.sort_by(f64::total_cmp);
        said += &format!("{name}\t{scale}\t{:.1} ms\n", ms[ms.len() / 2]);
    }
    std::fs::write(std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap()).join("frames.txt"), said).unwrap();
}
