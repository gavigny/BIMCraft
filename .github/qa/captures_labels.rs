//! Temporary: a title block's label clicked twice on its sheet, in the window, before and after. Never part of a pull request.
use super::*;

fn at(h: &Harness<BimApp>, sheet: Id, p: P2) -> Pos2 {
    let c = &h.state().canvas;
    c.rect.min + egui::Vec2::from(c.view(sheet).unwrap().px(p))
}

fn save(h: &mut Harness<BimApp>, name: &str) {
    for _ in 0..12 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    let folder = std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap());
    h.render().unwrap().save(folder.join(name)).unwrap();
}

#[test]
fn labels() {
    let caption = |x: f64, y: f64, s: &str| json!({"text": {"at": [x, y], "height": 2, "value": s, "valign": "bottom"}});
    let label = |x: f64, y: f64, h: f64, s: &str| json!({"text": {"at": [x, y], "height": h, "value": "", "valign": "bottom", "parts": [{"parameter": s}]}});
    let line = |a: [f64; 2], b: [f64; 2]| json!({"line": [a, b]});
    let family = json!({
        "name": "Studio", "category": "title_block", "types": {"A3": {}},
        "parameters": [
            {"name": "Sheet Width", "kind": "length", "value": 420}, {"name": "Sheet Height", "kind": "length", "value": 297},
            {"name": "Drawn By", "kind": "text", "instance": true, "value": "J. Reed"},
            {"name": "Checked By", "kind": "text", "instance": true, "value": ""},
        ],
        "symbols": [
            {"line": [[10, 10], [410, 10], [410, 287], [10, 287], [10, 10]], "style": "Wide Lines"},
            {"line": [[290, 10], [290, 100], [410, 100]], "style": "Wide Lines"},
            line([290.0, 82.0], [410.0, 82.0]), line([290.0, 64.0], [410.0, 64.0]), line([290.0, 46.0], [410.0, 46.0]),
            line([290.0, 28.0], [410.0, 28.0]), line([350.0, 10.0], [350.0, 46.0]),
            caption(293.0, 95.5, "PROJECT"), label(293.0, 86.0, 6.0, "Project Name"),
            caption(293.0, 77.5, "CLIENT"), label(293.0, 68.0, 5.0, "Client Name"),
            caption(293.0, 59.5, "SHEET TITLE"), label(293.0, 50.0, 6.0, "Sheet Name"),
            caption(293.0, 41.5, "DRAWN BY"), label(293.0, 32.0, 5.0, "Drawn By"),
            caption(353.0, 41.5, "CHECKED BY"), label(353.0, 32.0, 5.0, "Checked By"),
            caption(293.0, 23.5, "SCALE"), label(293.0, 14.0, 5.0, "Scale"),
            caption(353.0, 23.5, "SHEET"), label(353.0, 13.0, 7.0, "Sheet Number"),
        ],
    });
    let mut s = Session::new();
    s.script(&format!(
        r#"wall {{"points":[[0,0],[9000,0],[9000,6000],[0,6000]],"closed":true}}
family {family}
project_info {{"name":"Library","client":"City of Example"}}
sheet {{"number":"S-101","name":"Foundation plan","title_block":"Studio: A3"}}
place {{"sheet":"S-101","view":"Level 1","at":[150,170],"scale":50}}"#
    ))
    .unwrap();
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1280.0, 800.0])
        .with_pixels_per_point(1.5)
        .with_max_steps(64)
        .with_step_dt(0.25)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    h.run();
    let sheet = ids(&h, "sheet")[0];
    h.state_mut().open_sheet(Sheet::Paper(sheet));
    h.run();
    save(&mut h, "0-sheet.png");
    h.state_mut().canvas.show(sheet, P2(275.0, 2.0), P2(418.0, 106.0));
    let by = f64::from(h.state().canvas.rect.width()) / 165.0 / h.state().canvas.view(sheet).unwrap().scale;
    h.state_mut().canvas.zoom(sheet, by);
    h.run_steps(4);
    let name = at(&h, sheet, P2(297.0, 88.5));
    click_at(&mut h, name);
    save(&mut h, "1-first-click.png");
    click_at(&mut h, name);
    save(&mut h, "2-second-click.png");
    h.event(Event::Text("Harbour Library".into()));
    h.run_steps(3);
    save(&mut h, "3-typed.png");
    h.key_press(Key::Enter);
    h.run_steps(3);
    let checked = at(&h, sheet, P2(360.0, 34.0));
    h.hover_at(checked);
    save(&mut h, "4-entered.png");
    click_at(&mut h, checked);
    h.event(Event::Text("A. Bell".into()));
    h.run_steps(3);
    save(&mut h, "5-blank.png");
    h.key_press(Key::Enter);
    h.run_steps(3);
    let paper = at(&h, sheet, P2(280.0, 104.0));
    click_at(&mut h, paper);
    save(&mut h, "6-done.png");
    std::fs::write(std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap()).join("name.txt"), &h.state().session.model.name).unwrap();
}
