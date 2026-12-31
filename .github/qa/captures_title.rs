//! Temporary: a viewport's title selected on a sheet, in the window, before and after. Never part of a pull request.
use super::*;

#[test]
fn title() {
    let mut s = Session::new();
    s.script(
        r#"wall {"points":[[0,0],[9000,0],[9000,6000],[0,6000]],"closed":true}
sheet {"number":"S-101","name":"Foundation"}
text_type {"name":"Title Scale","size":2.5}
family {"name":"Centred Title","category":"annotation","types":{"Standard":{}},"text_types":{"Title Name":{"size":5,"underline":true}},"parameters":[{"name":"Name","kind":"text","instance":true,"value":""},{"name":"Scale","kind":"text","instance":true,"value":""}],"symbols":[{"text":{"at":[0,0],"height":5,"value":"{Name}","align":"center","valign":"top","text_type":"Title Name"}},{"text":{"at":[0,-7.5],"height":2.5,"value":"{Scale}","align":"center","valign":"top","text_type":"Title Scale"}}]}
viewport_type {"name":"Centred","title_source":"family","title_family":{"family":"Centred Title","type":"Standard","bindings":{"Name":"FOUNDATION PLAN","Scale":"{View Scale}"}}}
place {"sheet":"S-101","view":"Level 1","at":[200,170],"scale":100}"#,
    )
    .unwrap();
    let find = |s: &Session, f: &dyn Fn(&Element) -> bool| s.model.elements.iter().find(|(_, e)| f(e)).map(|(id, _)| *id).unwrap();
    let vp = find(&s, &|e| matches!(e, Element::Viewport(_)));
    let sheet = find(&s, &|e| matches!(e, Element::Sheet(_)));
    s.execute("modify", &json!({"ids": [vp], "type": "Centred"})).unwrap();
    s.execute("modify", &json!({"ids": [vp], "title_offset": [45, -4]})).unwrap();
    let [lo, hi] = bimcraft_core::sheet::title_bounds(&s.model, vp).unwrap();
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
    h.state_mut().open_sheet(Sheet::Paper(sheet));
    h.run();
    h.state_mut().selection = vec![vp];
    for _ in 0..40 {
        h.run();
        if h.state().settled() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let now = h.state().canvas.current_view(sheet).unwrap().scale;
    h.state_mut().canvas.zoom(sheet, 6.0 / now);
    h.state_mut().canvas.centre(sheet, bimcraft_core::geom::P2(215.0, 135.0));
    for _ in 0..20 {
        h.run();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let folder = std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap());
    std::fs::write(folder.join("bounds.txt"), format!("{lo:?} {hi:?}")).unwrap();
    h.render().unwrap().save(folder.join("title.png")).unwrap();
}
