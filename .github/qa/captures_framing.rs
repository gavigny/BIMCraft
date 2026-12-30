//! Temporary: pictures for the pull request, drawn on GitHub on the base and on the branch. Never part of a pull request.

use super::*;

fn folder() -> std::path::PathBuf {
    std::env::var("CAPTURES_PR").map(std::path::PathBuf::from).unwrap()
}

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c}: {e}"))
}

/// A bay of 7.2 by 6 m on four steel columns, girders on two sides, and a framing system between them;
/// and whether this version's systems lay beams.
fn bay() -> (Session, Id, bool) {
    let mut s = Session::new();
    run(&mut s, "beam", json!({"points": [[0, 0], [7200, 0]], "type": "IPE 400", "level": "Level 2"}));
    run(&mut s, "beam", json!({"points": [[0, 6000], [7200, 6000]], "type": "IPE 400", "level": "Level 2"}));
    for x in [0, 7200] {
        run(&mut s, "beam", json!({"points": [[x, 0], [x, 6000]], "type": "IPE 300", "level": "Level 2"}));
    }
    for at in [[0, 0], [7200, 0], [7200, 6000], [0, 6000]] {
        run(&mut s, "structural_column", json!({"at": at, "type": "HEA 200", "level": "Level 1"}));
    }
    run(&mut s, "type", json!({"category": "framing", "name": "Joists 38 x 235", "spacing": 1200, "thickness": 38, "depth": 235, "direction": "y"}));
    let laid = json!({"category": "framingsystem", "name": "Floor Beams", "beam_type": "IPE 200", "start": 0, "spacing": 1200, "end": 0, "direction": "y"});
    let beams = s.execute("type", &laid).is_ok();
    if !beams {
        run(&mut s, "type", json!({"category": "framingsystem", "name": "Floor Beams", "framing_type": "Joists 38 x 235"}));
    }
    let mut p = json!({"kind": "manual", "name": "Framing System 1", "type": "Floor Beams", "generate": true,
        "outline": [[0, 0], [7200, 0], [7200, 6000], [0, 6000]]});
    if beams {
        p["level"] = json!("Level 2");
    }
    let id = run(&mut s, "framing_system", p)["id"].as_u64().unwrap();
    (s, id, beams)
}

fn sharp(mut s: Session, size: [f32; 2]) -> Harness<'static, BimApp> {
    bimcraft_core::sheet::kept::HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    s.mark_saved();
    let mut app = BimApp::new(s);
    (app.profile, app.docking) = (crate::style::Profile::Rev, crate::dock::Docking::revit());
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .allow_missing_glyphs()
        .with_size(size)
        .with_pixels_per_point(1.5)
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
    let mut img = h.render().unwrap();
    for p in img.pixels_mut() {
        let a = u32::from(p.0[3]);
        for c in &mut p.0[..3] {
            *c = ((u32::from(*c) * a + 255 * (255 - a)) / 255) as u8;
        }
        p.0[3] = 255;
    }
    img.save(folder().join(format!("{name}.png"))).unwrap();
}

fn opened(size: [f32; 2]) -> (Harness<'static, BimApp>, Id, bool) {
    let (s, id, beams) = bay();
    let mut h = sharp(s, size);
    let second = h.state().session.model.levels()[1].0;
    h.state_mut().open_sheet(Sheet::Plan(second));
    h.run();
    h.state_mut().selection = vec![id];
    h.run();
    (h, id, beams)
}

#[test]
fn plan_and_properties() {
    let (mut h, id, beams) = opened([1280.0, 1240.0]);
    shot(&mut h, "plan-system");
    let m = &h.state().session.model;
    let Some(Element::FramingSystem(sys)) = m.elements.get(id) else { panic!("no system") };
    let member = m.elements.id(sys.members[if beams { 0 } else { 1 }]).unwrap();
    h.state_mut().selection = vec![member];
    shot(&mut h, "plan-member");
    if beams {
        let at = h.state().screen(P2(1200.0, 3000.0));
        right_click_at(&mut h, at);
        shot(&mut h, "plan-menu");
    }
}

/// An opening made by hand, one beam deleted and the next cut short, the type's beams made heavier, then another spacing.
#[test]
fn by_hand() {
    let (mut h, id, beams) = opened([1280.0, 1240.0]);
    if !beams {
        return;
    }
    let of = |h: &Harness<BimApp>| match h.state().session.model.elements.get(id) {
        Some(Element::FramingSystem(sys)) => sys.members.iter().filter_map(|g| h.state().session.model.elements.id(*g)).collect::<Vec<Id>>(),
        _ => Vec::new(),
    };
    let was = of(&h);
    assert_eq!(was.len(), 5);
    h.state_mut().run("delete", json!({"ids": [was[1]]}));
    h.state_mut().run("modify", json!({"id": was[2], "end": [3600, 3500]}));
    h.run();
    shot(&mut h, "by-hand");
    h.state_mut().run("type", json!({"category": "framingsystem", "name": "Floor Beams", "beam_type": "IPE 270"}));
    h.run();
    assert_eq!(of(&h).len(), 4);
    shot(&mut h, "by-hand-type");
    h.state_mut().run("type", json!({"category": "framingsystem", "name": "Floor Beams", "spacing": 900}));
    h.run();
    assert_eq!(of(&h).len(), 7);
    shot(&mut h, "by-hand-spacing");
    h.state_mut().run("delete", json!({"ids": [id]}));
    h.run();
    shot(&mut h, "independent");
}

#[test]
fn three_d() {
    let (s, id, _) = bay();
    let mut h = sharp(s, [1280.0, 800.0]);
    h.state_mut().open_sheet(Sheet::View3D);
    h.state_mut().selection = vec![id];
    shot(&mut h, "3d");
}

#[test]
fn type_window() {
    let (mut h, _, beams) = opened([1280.0, 900.0]);
    press(&mut h, "Edit Type");
    shot(&mut h, "type");
    if beams {
        press(&mut h, "Edit Beam Type");
        shot(&mut h, "type-beam");
    }
}

/// The Framing Rule of a system, opened from its type's window: the way a joist's settings are reached in both versions.
#[test]
fn rule_window() {
    let (mut s, _, _) = bay();
    run(&mut s, "type", json!({"category": "framingsystem", "name": "Joists", "framing_type": "Joists 38 x 235"}));
    let square = json!([[0, 8000], [6000, 8000], [6000, 12000], [0, 12000]]);
    let id = run(&mut s, "framing_system", json!({"kind": "manual", "name": "J", "type": "Joists", "outline": square, "generate": true}));
    let mut h = sharp(s, [1280.0, 1000.0]);
    h.state_mut().selection = vec![id["id"].as_u64().unwrap()];
    h.run();
    press(&mut h, "Edit Type");
    press(&mut h, "Edit");
    shot(&mut h, "rule");
}

/// The Framing Rule of a floor, opened from the floor, and its other tabs.
#[test]
fn rule_tabs() {
    let (mut s, _, _) = bay();
    let slab = json!([[0, 8000], [6000, 8000], [6000, 12000], [0, 12000]]);
    let floor = run(&mut s, "floor", json!({"level": "Level 2", "boundary": slab}))["id"].as_u64().unwrap();
    let mut h = sharp(s, [1280.0, 1000.0]);
    let model = std::sync::Arc::clone(&h.state().session.model);
    let dialog = crate::properties::TypeDialog::new(&model, "framing", "Joists 38 x 235".to_string(), vec![floor], false);
    h.state_mut().type_dialog = Some(dialog);
    h.run();
    shot(&mut h, "rule-floors");
    if h.query_all_by_label("Settings for:").next().is_some() {
        press_near(&mut h, "Roofs", "Settings for:");
        shot(&mut h, "rule-roofs");
        press_near(&mut h, "Walls", "Settings for:");
        shot(&mut h, "rule-walls");
    }
}

/// The project's beams in a schedule: how many of each type, and how long.
#[test]
fn schedule() {
    let (mut s, _, _) = bay();
    let rows = run(&mut s, "schedule", json!({"category": "beam"}));
    std::fs::write(folder().join("schedule.json"), serde_json::to_string_pretty(&rows).unwrap()).unwrap();
}

#[test]
fn profile() {
    let (mut h, id, beams) = opened([1280.0, 1240.0]);
    if !beams { return; }
    press(&mut h, "Modify | Framing Systems");
    shot(&mut h,"modify-system");
    press(&mut h, "Edit Boundary");
    shot(&mut h,"editor");
    press(&mut h, "Rectangle");
    click(&mut h, P2(1800.0, 2100.0));
    click(&mut h, P2(4200.0, 3600.0));
    shot(&mut h, "rectangle");
    press(&mut h, "Finish Edit Mode");
    assert!(h.state().sketch.is_none(), "{}", h.state().status.text);
    shot(&mut h,"opening");
    let m=&h.state().session.model;
    let Some(Element::FramingSystem(sys))=m.elements.get(id) else { panic!("system missing") };
    let pieces: Vec<_> = sys.members.iter().filter_map(|g| m.elements.id(*g)).filter(|b| {
        m.elements.get(*b).and_then(Element::run).is_some_and(|r| r.start.dist(r.end) < 5900.0)
    }).collect();
    assert_eq!(pieces.len(),4,"{:?}",sys.holes);
    for &piece in &pieces {assert_eq!(bimcraft_core::framing::beams::system_of(m,piece),Some(id));}
    h.state_mut().selection = pieces.clone();
    shot(&mut h, "four");
    h.state_mut().selection = vec![pieces[1]];
    shot(&mut h, "piece");
    key(&mut h, Key::Delete);
    shot(&mut h, "piece-gone");
    h.state_mut().run("type", json!({"category": "framingsystem", "name": "Floor Beams", "spacing": 900}));
    h.state_mut().selection = vec![id];
    shot(&mut h,"opening-spacing");
    h.state_mut().open_sheet(Sheet::View3D);
    h.state_mut().selection.clear();
    shot(&mut h, "opening-3d");
}

#[test]
fn spacing_rule() {
    let (mut h, id, _) = opened([1280.0, 1240.0]);
    type_role(&mut h, Role::TextInput, "Spacing", "1500");
    shot(&mut h, "spacing-fixed");
    choose(&mut h, "Spacing Rule", "Maximum");
    shot(&mut h, "spacing-maximum");
    assert_eq!(field(&h, id, "beams")["actual_spacing"], 1440.0, "{}",h.state().status.text);
    h.state_mut().session.execute("type",&json!({"category":"framingsystem","name":"Floor Beams","spacing_rule":"maximum","spacing":1400})).unwrap();
    press(&mut h,"Edit Type");
    shot(&mut h,"type-maximum");
}
