use super::*;

fn stat(kind: ChangeKind) -> FileDiffStat {
    FileDiffStat {
        path: PathBuf::from("lib/shop.ex"),
        old_path: None,
        kind,
        added: 1,
        deleted: 1,
        lines: vec![3],
        old_lines: vec![3],
        probe: Vec::new(),
        removed: Vec::new(),
        inserted: Vec::new(),
        removed_at: Vec::new(),
        inserted_at: Vec::new(),
    }
}

fn json_of(kind: ChangeKind, why: Unnarrowed) -> serde_json::Value {
    let narrowing = Narrowing::of(Path::new("lib/shop.ex"), &stat(kind), &Err(why));
    serde_json::to_value(narrowing).unwrap()
}

#[test]
fn every_cause_has_the_code_the_json_promises() {
    let cases = [
        (
            ChangeKind::Modified,
            Unnarrowed::Language,
            "language",
            "its language does not tell functions",
        ),
        (
            ChangeKind::Modified,
            Unnarrowed::NoLines,
            "no_lines",
            "no changed line is known",
        ),
        (
            ChangeKind::Modified,
            Unnarrowed::Outside(3),
            "outside",
            "line 3 is outside every function",
        ),
        (
            ChangeKind::Modified,
            Unnarrowed::CompileTime(3, "@derive".to_string()),
            "compile_time",
            "line 3 sets @derive, read when the module compiles",
        ),
        (
            ChangeKind::Modified,
            Unnarrowed::Unread(3, "@limit".to_string()),
            "unread",
            "line 3 sets @limit, which no function reads",
        ),
        (
            ChangeKind::Modified,
            Unnarrowed::Routes(3),
            "routes",
            "line 3 declares routes, read when the router compiles",
        ),
        (
            ChangeKind::Renamed,
            Unnarrowed::Outside(3),
            "outside",
            "line 3 is outside every function",
        ),
        (
            ChangeKind::Added,
            Unnarrowed::Outside(3),
            "new_file",
            "new file",
        ),
        (
            ChangeKind::Deleted,
            Unnarrowed::Routes(3),
            "deleted",
            "deleted",
        ),
    ];
    for (kind, why, cause, reason) in cases {
        let json = json_of(kind, why.clone());
        assert_eq!(json["cause"], cause, "{kind:?} {why:?}");
        assert_eq!(json["reason"], reason, "{kind:?} {why:?}");
        assert_eq!(json["functions"], serde_json::Value::Null);
    }
}

#[test]
fn a_narrowed_file_has_no_cause() {
    let narrowed = Narrowed {
        functions: ["show".to_string()].into(),
        ..Narrowed::default()
    };
    let narrowing = Narrowing::of(
        Path::new("lib/shop.ex"),
        &stat(ChangeKind::Modified),
        &Ok(narrowed),
    );
    let json = serde_json::to_value(narrowing).unwrap();
    assert!(json.get("cause").is_none());
    assert_eq!(json["functions"], serde_json::json!(["show"]));
}
