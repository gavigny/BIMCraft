//! Temporary: Hidden Line Style in a plan's properties. Never part of a pull request.
use super::*;

#[test]
fn window() {
    let mut s = Session::new();
    s.script(include_str!("../../../../.github/qa/scene.txt")).unwrap();
    let styled: String = include_str!("../../../../.github/qa/styled.txt").lines().take(2).map(|l| format!("{l}\n")).collect();
    s.script(&styled).unwrap();
    let level = s.model.levels()[1].0;
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size([1440.0, 1040.0])
        .with_max_steps(32)
        .with_step_dt(0.25)
        .build_ui_state(|ui, app: &mut BimApp| app.show(ui), app);
    h.run();
    h.state_mut().open_sheet(Sheet::Plan(level));
    h.run();
    h.get_by_role_and_label(Role::ComboBox, "Hidden Line Style").scroll_to_me();
    h.run();
    let folder = std::path::PathBuf::from(std::env::var("CAPTURES_PR").unwrap());
    for (name, style) in [("window-automatic", None), ("window-styled", Some("Supports below"))] {
        if let Some(style) = style {
            choose(&mut h, "Hidden Line Style", style);
        }
        for _ in 0..40 {
            h.run();
            if h.state().settled() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        h.run();
        h.render().unwrap().save(folder.join(format!("{name}.png"))).unwrap();
    }
}
