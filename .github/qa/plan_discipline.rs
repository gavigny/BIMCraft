//! Temporary: the hidden lines of posts under a wall of the storey above, in the window. Never part of a pull request.
use super::*;

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c}: {e}"))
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
fn hidden_lines() {
    let mut s = Session::new();
    run(&mut s, "type", json!({"category": "structuralcolumn", "name": "Post", "width": 200, "depth": 200}));
    let level = s.model.levels()[1].0;
    run(&mut s, "scale", json!({"view": level, "scale": 50}));
    for storey in ["Level 1", "Level 2"] {
        run(&mut s, "wall", json!({"points": [[0, 0], [6000, 0], [6000, 4200], [0, 4200]], "closed": true, "level": storey, "type": "Exterior - 300mm"}));
    }
    run(&mut s, "beam", json!({"points": [[0, 2000], [6000, 2000]], "level": "Level 2", "offset": -300}));
    // Under the wall whole, half out of it, and clear of it.
    for at in [[0, 2000], [6000, 2000], [1800, 0], [4200, 200], [3000, 2000]] {
        run(&mut s, "structural_column", json!({"at": at, "level": "Level 1", "height": 2600, "type": "Post"}));
    }
    run(&mut s, "modify", json!({"id": level, "view_range": {"cut": 1200, "bottom": -600, "depth": -600}}));
    run(&mut s, "floor", json!({"level":"Level 2","boundary":[[500,500],[5500,500],[5500,3700],[500,3700]],
        "openings":[[[2600,1400],[2600,2600],[3400,2600],[3400,1400]]]}));
    run(&mut s, "graphics", json!({"view":level,"categories":{"structuralcolumn":{"projection":{"color":[190,36,46]}},"beam":{"projection":{"color":[0,61,155]}}}}));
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
    h.get_by_role_and_label(Role::ComboBox, "Show Hidden Lines").scroll_to_me();
    h.run();
    for (name,disc,mode) in [("arch","architectural","by_discipline"),("struct","structural","by_discipline"),("none","structural","none"),("all","architectural","all")] {
        run(&mut h.state_mut().session,"graphics", json!({"view":level,"discipline":disc,"show_hidden_lines":mode}));
        let now = h.state().canvas.current_view(level).unwrap().scale;
        h.state_mut().canvas.centre(level, P2(3000.0, 2100.0));
        h.state_mut().canvas.zoom(level, 0.145 / now);
        shot(&mut h, name);
    }
}
