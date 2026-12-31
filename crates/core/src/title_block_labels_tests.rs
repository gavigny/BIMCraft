//! A title block's labels changed on their sheet (`title_block {sheet, values}`): each value goes where it is kept, the
//! project's information, the sheet, its sheet type, the title block or its type, so the other sheets change or not with it.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::family::title_block::labels::{self, Lettered, Of};
use crate::geom::P2;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

/// An office's title block, A3, a label for each kind of parameter it reads, ten millimetres apart from the bottom up, and two
/// sheets of it.
fn office(s: &mut Session) -> [u64; 2] {
    run(s, "parameter", json!({"name": "Drawn By", "kind": "text", "categories": ["sheet"]}));
    run(s, "parameter", json!({"name": "Discipline", "kind": "text", "scope": "type", "categories": ["sheet"]}));
    run(s, "parameter", json!({"name": "Contract", "kind": "text", "categories": ["project"]}));
    run(s, "parameter", json!({"name": "Checked By", "kind": "text", "categories": ["titleblock"]}));
    let label = |k: usize, parts: Value| json!({"text": {"at": [10, 10 * (k + 1)], "height": 4, "value": "", "parts": parts}});
    let one = |k: usize, name: &str| label(k, json!([{"parameter": name}]));
    let mut symbols: Vec<Value> = [
        "Project Name",
        "Project Address",
        "Contract",
        "Sheet Name",
        "Drawn By",
        "Discipline",
        "Checked By",
        "Stamp",
        "Bay",
        "Phone",
        "Twice",
        "Scale",
        "Sheet Count",
    ]
    .into_iter()
    .enumerate()
    .map(|(k, name)| one(k, name))
    .collect();
    symbols.push(label(13, json!([{"parameter": "Project Number", "suffix": "-"}, {"parameter": "Sheet Number"}])));
    symbols.push(json!({"text": {"at": [10, 150], "height": 4, "value": "DRAWN BY"}}));
    let text = |name: &str, instance: bool, value: &str| json!({"name": name, "kind": "text", "instance": instance, "value": value});
    run(
        s,
        "family",
        json!({
            "name": "Office", "category": "title_block", "types": {"A3": {}},
            "parameters": [
                {"name": "Sheet Width", "kind": "length", "value": 420}, {"name": "Sheet Height", "kind": "length", "value": 297},
                text("Drawn By", true, ""), text("Discipline", true, ""), text("Contract", true, ""), text("Checked By", true, ""),
                text("Stamp", true, "DRAFT"), text("Phone", false, "555-0100"),
                {"name": "Bay", "kind": "length", "instance": true, "value": 1200},
                {"name": "Twice", "kind": "length", "instance": true, "formula": "2 * Bay"},
            ],
            "symbols": symbols,
        }),
    );
    ["S-000", "S-100"].map(|n| run(s, "sheet", json!({"number": n, "name": "Plans", "title_block": "Office: A3"}))["id"].as_u64().unwrap())
}

fn labels_on(s: &Session, sheet: u64) -> Vec<Lettered> {
    labels::on(&s.model, sheet).unwrap_or_else(|e| panic!("{e}"))
}

/// The label that reads `name` on `sheet`.
fn label(s: &Session, sheet: u64, name: &str) -> Lettered {
    labels_on(s, sheet).into_iter().find(|l| l.reads.iter().any(|r| r.name == name)).unwrap_or_else(|| panic!("no label of {name}"))
}

fn says(s: &Session, sheet: u64, name: &str) -> String {
    label(s, sheet, name).text
}

fn set(s: &mut Session, sheet: u64, name: &str, value: Value) -> Result<Value, String> {
    s.execute("title_block", &json!({"sheet": sheet, "values": {name: value}}))
}

#[test]
fn a_label_changed_on_a_sheet_changes_what_it_reads_where_it_is_kept() {
    let mut s = Session::new();
    let [first, other] = office(&mut s);
    // Of the project's information, on every sheet.
    let steps = s.history().len();
    set(&mut s, first, "Project Name", json!("12 PLEX")).unwrap();
    assert_eq!(s.model.name, "12 PLEX", "the project's name is its name");
    assert_eq!(s.history().len(), steps + 1, "one undo step");
    set(&mut s, first, "Project Address", json!("1 Quay St\nQuebec")).unwrap();
    set(&mut s, first, "Contract", json!("C-42")).unwrap();
    assert_eq!(run(&mut s, "project_info", json!({}))["address"], "1 Quay St\nQuebec");
    // Of the sheet's type, on every sheet of it.
    set(&mut s, first, "Discipline", json!("STR")).unwrap();
    // Of the title block's type, on every sheet with it.
    set(&mut s, first, "Phone", json!("555-0199")).unwrap();
    for sheet in [first, other] {
        for (name, want) in [
            ("Project Name", "12 PLEX"),
            ("Project Address", "1 Quay St\nQuebec"),
            ("Contract", "C-42"),
            ("Discipline", "STR"),
            ("Phone", "555-0199"),
        ] {
            assert_eq!(says(&s, sheet, name), want, "{name} on {sheet}");
        }
    }
    // Of the sheet or the title block on it, there alone.
    for (name, was, value) in
        [("Sheet Name", "Plans", "Cover"), ("Drawn By", "", "J. Santa"), ("Checked By", "", "A. Bell"), ("Stamp", "DRAFT", "ISSUED")]
    {
        set(&mut s, first, name, json!(value)).unwrap();
        assert_eq!((says(&s, first, name).as_str(), says(&s, other, name).as_str()), (value, was), "{name}");
    }
    assert_eq!(s.model.sheet(first).unwrap().name, "Cover");
    // A length, typed in the project's units, and what is worked out from it.
    set(&mut s, first, "Bay", json!("1500")).unwrap();
    assert_eq!((says(&s, first, "Bay").as_str(), says(&s, first, "Twice").as_str()), ("1500", "3000"));
    run(&mut s, "undo", json!({}));
    assert_eq!(says(&s, first, "Bay"), "1200");
}

#[test]
fn a_label_is_emptied_and_stays_empty() {
    let mut s = Session::new();
    let [first, _] = office(&mut s);
    for (name, value) in [("Contract", "C-42"), ("Drawn By", "J. Santa"), ("Project Address", "1 Quay St")] {
        set(&mut s, first, name, json!(value)).unwrap();
        set(&mut s, first, name, json!("")).unwrap();
        assert_eq!(says(&s, first, name), "", "{name}");
    }
    run(&mut s, "modify", json!({"ids": [first], "approved_by": "CD"}));
    set(&mut s, first, "Approved By", Value::Null).unwrap();
    assert_eq!(s.model.sheet(first).unwrap().approved_by, "");
    // Its family's value doesn't come back in its place.
    set(&mut s, first, "Stamp", Value::Null).unwrap();
    assert_eq!(says(&s, first, "Stamp"), "");
}

#[test]
fn what_a_label_only_shows_is_refused_and_nothing_changes() {
    let mut s = Session::new();
    let [first, _] = office(&mut s);
    let before = std::sync::Arc::clone(&s.model);
    for (name, value) in [
        ("Scale", json!("1 : 50")),
        ("Sheet Count", json!("9")),
        ("Twice", json!("1")),
        ("Nothing", json!("x")),
        ("Project Name", json!(" ")),
        ("Sheet Number", json!("S-100")),
        ("Bay", json!("wide")),
        ("Stamp", json!({"a": 1})),
    ] {
        let e = set(&mut s, first, name, value).unwrap_err();
        assert!(e.contains(name) || e.contains("S-100"), "{name}: {e}");
        assert!(*s.model == *before, "{name} left the project changed");
    }
    // Several are all or nothing.
    assert!(s.execute("title_block", &json!({"sheet": first, "values": {"Stamp": "ISSUED", "Twice": 1}})).is_err());
    assert_eq!(says(&s, first, "Stamp"), "DRAFT");
    assert!(s.execute("title_block", &json!({"values": {"Stamp": "x"}})).is_err(), "of no sheet");
    let bare = run(&mut s, "sheet", json!({"title_block": "none"}))["id"].as_u64().unwrap();
    assert!(set(&mut s, bare, "Project Name", json!("x")).unwrap_err().contains("no title block"));
}

#[test]
fn a_sheets_labels_are_read_with_whose_value_each_is() {
    let mut s = Session::new();
    let [first, _] = office(&mut s);
    let steps = s.history().len();
    let r = run(&mut s, "title_block", json!({"sheet": "S-000"}));
    assert_eq!(s.history().len(), steps, "a read is no undo step");
    assert_eq!((r["title_block"].as_str(), r["sheet"].as_u64()), (Some("Office: A3"), Some(first)));
    let read = |name: &str| {
        let labels = r["labels"].as_array().unwrap();
        labels
            .iter()
            .flat_map(|l| l["reads"].as_array().unwrap())
            .find(|x| x["name"] == name)
            .unwrap_or_else(|| panic!("{name}: {r}"))
            .clone()
    };
    for (name, of) in [
        ("Project Name", "project"),
        ("Contract", "project"),
        ("Sheet Name", "sheet"),
        ("Drawn By", "sheet"),
        ("Discipline", "sheet_type"),
        ("Checked By", "title_block"),
        ("Stamp", "title_block"),
        ("Phone", "title_block_type"),
    ] {
        assert_eq!(read(name)["of"], of, "{name}");
    }
    for name in ["Scale", "Sheet Count", "Twice"] {
        assert!(read(name)["read_only"].is_string(), "{name}: {}", read(name));
    }
    // A label of two parameters says both; a text of the family's own words isn't a label.
    let both = r["labels"].as_array().unwrap().iter().find(|l| l["reads"].as_array().unwrap().len() == 2).unwrap().clone();
    assert_eq!((both["text"].as_str(), both["reads"][1]["name"].as_str()), (Some("S-000"), Some("Sheet Number")));
    assert!(!r["labels"].to_string().contains("DRAWN BY"));
}

#[test]
fn a_label_is_found_by_a_point_on_the_paper_even_one_that_says_nothing() {
    let mut s = Session::new();
    let [first, _] = office(&mut s);
    let all = labels_on(&s, first);
    let found = |p: P2| labels::at(&all, p, 0.5).map(|l| l.reads[0].name.clone());
    // Its lettering stands on x = 10, the middle of its line at its height.
    assert_eq!(found(P2(12.0, 10.0)).as_deref(), Some("Project Name"));
    assert_eq!(found(P2(12.0, 80.0)).as_deref(), Some("Stamp"));
    let blank = label(&s, first, "Checked By");
    assert_eq!((blank.text.as_str(), blank.reads[0].text.as_str(), blank.reads[0].of), ("", "", Ok(Of::TitleBlock)));
    assert_eq!(found(P2(12.0, 70.0)).as_deref(), Some("Checked By"), "it has the box its parameter's name would take");
    assert_eq!(found(P2(200.0, 200.0)), None);
    assert_eq!(found(P2(12.0, 150.0)), None, "a text of the family's own words");
}

#[test]
fn hostile_values_of_every_label_leave_a_sound_project() {
    let mut s = Session::new();
    let [first, _] = office(&mut s);
    let names: Vec<String> = labels_on(&s, first).into_iter().flat_map(|l| l.reads).map(|r| r.name).collect();
    let hostile = [
        json!(1e300),
        json!(-1),
        json!(true),
        json!([]),
        json!([[1]]),
        json!({"a": {}}),
        json!("x".repeat(100_000)),
        json!("a\u{0}\r\nb"),
        json!("1e999"),
        json!("-5e-324"),
    ];
    for name in names.iter().map(String::as_str).chain(["", "Sheet Width", "\n"]) {
        for value in &hostile {
            let _ = set(&mut s, first, name, value.clone());
            assert_eq!(s.model.check(), Ok(()), "{name}: {value}");
            assert!(labels::on(&s.model, first).is_ok(), "{name}: {value}");
        }
    }
    for values in [json!([]), json!("x"), json!(5)] {
        assert!(s.execute("title_block", &json!({"sheet": first, "values": values})).is_err());
    }
}
