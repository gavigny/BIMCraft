//! Temporary: what a plan takes to draw at each zoom, on the base and on the branch. Never part of a pull request.
use bimcraft_core::{engine::Session, model::Element, render};
use serde_json::json;
use std::hint::black_box;
use std::time::Instant;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let mut s = Session::new();
    s.execute("tower", &json!({"storeys": 2, "annotation": true})).unwrap();
    let level = s.model.levels()[0].0;
    let guid = s.model.guid(level);
    let on = |e: &Element| s.model.level_of(e) == Some(guid);
    let tags = s.model.elements.values().filter(|e| matches!(e, Element::Tag(_))).count();
    // A door in the middle of the storey.
    let doors: Vec<_> = s.model.elements.iter().filter(|(_, e)| matches!(e, Element::Door(_)) && on(e)).map(|(id, _)| *id).collect();
    let at = s.model.anchor(doors[doors.len() / 2]).unwrap();
    println!("# {which}: {} elements, {tags} tags", s.model.elements.len());
    let fit = render::plan(&s.model, level, 1920, 1080).view;
    for zoom in [fit.scale, 0.05, 0.2, 1.0, 3.0, 10.0, 50.0] {
        let whole = zoom == fit.scale;
        let view = render::View { scale: zoom, cx: if whole { fit.cx } else { at.0 }, cy: if whole { fit.cy } else { at.1 }, ..fit };
        let d = render::draw_near(&s.model, level, view);
        let mut draws = Vec::new();
        for _ in 0..if whole { 9 } else { 31 } {
            let start = Instant::now();
            black_box(render::draw_near(&s.model, level, view));
            draws.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let mut pixels = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            black_box(render::png(&d).unwrap());
            pixels.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        println!("{which}\t{zoom:.4}\t{}\t{:.3}\t{:.2}", d.prims.len(), median(draws), median(pixels));
    }
}
