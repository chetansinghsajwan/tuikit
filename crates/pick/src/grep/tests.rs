//! Tests for the content search.

use super::*;

#[test]
fn globs_include_and_exclude_by_comma_list() {
    let d = std::env::temp_dir().join(format!("pick-globs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::create_dir_all(d.join("tests")).unwrap();
    for f in ["src/a.rs", "src/b.txt", "tests/c.rs"] {
        std::fs::write(d.join(f), "x").unwrap();
    }
    let found = |inc: &str, exc: &str| -> Vec<String> {
        let o = Options { include: inc.into(), exclude: exc.into(), ..Options::default() };
        let mut walk = ignore::WalkBuilder::new(&d);
        if let Some(ov) = globs(&d, &o).unwrap() {
            walk.overrides(ov);
        }
        let mut v: Vec<String> = walk
            .build()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| e.path().strip_prefix(&d).unwrap().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    };
    assert_eq!(found("", "").len(), 3);
    assert_eq!(found("*.rs", ""), ["src/a.rs", "tests/c.rs"]);
    assert_eq!(found("*.rs", "tests/"), ["src/a.rs"]);
    assert_eq!(found("", "*.txt, tests/"), ["src/a.rs"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn an_invalid_glob_is_an_error_not_an_unfiltered_search() {
    let d = std::env::temp_dir();
    let bad = Options { include: "*.rs, [".into(), ..Options::default() };
    let err = globs(&d, &bad).unwrap_err();
    assert!(err.contains("invalid glob"), "{err}");

    let bad = Options { exclude: "[".into(), ..Options::default() };
    assert!(globs(&d, &bad).is_err());
}
