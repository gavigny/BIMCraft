# The benchmark opens a view by kind and id, and tiles the views on screen. For measuring only, never part of a pull request.
p = "source/crates/ui-egui/src/bench.rs"
s = open(p, encoding="utf-8").read()
def put(a, b):
    global s
    assert s.count(a) == 1, a
    s = s.replace(a, b)
put("    ViewSection(bool),\n", "    ViewSection(bool),\n    ViewId(String, u32),\n    Tile,\n    Untile,\n")
put('            "view" if rest == "section" =>', '''            "tile" => Step::Tile,
            "untile" => Step::Untile,
            "view" if rest.split_whitespace().count() == 3 && rest.starts_with("id ") => {
                let mut w = rest.split_whitespace().skip(1);
                let kind = w.next().unwrap_or("").to_string();
                Step::ViewId(kind, count(w.next().unwrap_or("").parse().map_err(|_| bad("an id"))?)?)
            }
            "view" if rest == "section" =>''')
put("if (1.0..=100_000.0).contains(&x)", "if (1.0..=10_000_000.0).contains(&x)")
put("            Step::ViewSection(elevation) => {", '''            Step::ViewId(kind, id) => {
                let id = bimcraft_core::model::Id::from(id);
                let sheet = match kind.as_str() {
                    "plan" => crate::Sheet::Plan(id),
                    "section" => crate::Sheet::Section(id),
                    "drafting" => crate::Sheet::Drafting(id),
                    _ => crate::Sheet::Paper(id),
                };
                app.open_sheet(sheet);
                self.finish(None);
            }
            Step::Tile => {
                app.tile_views();
                self.finish(Some(format!("{} views", app.views.len())));
            }
            Step::Untile => {
                app.dock_all_views();
                self.finish(None);
            }
            Step::ViewSection(elevation) => {''')
open(p, "w", encoding="utf-8", newline="\n").write(s)
