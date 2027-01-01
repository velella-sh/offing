use offing::port::detector_inputs::{
    declares_input, detector_sparse_patterns, trim_trailing_slashes,
};
use offing::types::DetectorInputs;

fn inputs(
    file_names: Option<&[&str]>,
    extensions: Option<&[&str]>,
    source_extensions: Option<&[&str]>,
    directories: Option<&[&str]>,
) -> DetectorInputs {
    let owned = |values: Option<&[&str]>| {
        values.map(|items| items.iter().map(|item| (*item).to_owned()).collect())
    };
    DetectorInputs {
        file_names: owned(file_names),
        extensions: owned(extensions),
        source_extensions: owned(source_extensions),
        directories: owned(directories),
    }
}

#[test]
fn trim_trailing_slashes_is_linear_and_keeps_the_rest() {
    assert_eq!(trim_trailing_slashes("vendor"), "vendor");
    assert_eq!(trim_trailing_slashes("vendor/"), "vendor");
    assert_eq!(trim_trailing_slashes("vendor///"), "vendor");
    assert_eq!(trim_trailing_slashes("a/b/"), "a/b");
    let attack = format!("vendor/{}", "/".repeat(100_000));
    assert_eq!(trim_trailing_slashes(&attack), "vendor");
    assert_eq!(trim_trailing_slashes("/"), "");
}

#[test]
fn declares_input_matches_names_wildcards_extensions_and_directories() {
    let inputs = inputs(
        Some(&["package.json", "requirements*.txt", "*.Dockerfile"]),
        Some(&[".csproj"]),
        Some(&[".ts"]),
        Some(&[".github/workflows/"]),
    );
    for path in [
        "package.json",
        "a/b/Package.JSON",
        "requirements.txt",
        "requirements-dev.txt",
        "x/api.Dockerfile",
        "src/App.csproj",
        "src/index.ts",
        ".github/workflows/ci.yml",
        "sub/.github/workflows/x.yml",
        "./package.json",
        "src\\index.ts",
    ] {
        assert!(declares_input(&inputs, path).unwrap(), "{path}");
    }
    for path in [
        "package.jsonx",
        "notes.txt",
        "src/index.js",
        ".github/ci.yml",
        "workflows/ci.yml",
        "xgithub/workflows/a.yml",
        "requirements.md",
    ] {
        assert!(!declares_input(&inputs, path).unwrap(), "{path}");
    }
    let empty = DetectorInputs {
        file_names: None,
        extensions: None,
        directories: None,
        source_extensions: None,
    };
    assert!(!declares_input(&empty, "package.json").unwrap());
}

#[test]
fn sparse_patterns_apply_git_case_and_sort_like_javascript() {
    let declarations = vec![
        inputs(Some(&["Package.json"]), None, None, None),
        inputs(
            None,
            Some(&[".csproj"]),
            Some(&[".ts"]),
            Some(&[".github/workflows/", "vendor"]),
        ),
    ];
    assert_eq!(
        detector_sparse_patterns(&declarations).unwrap(),
        vec![
            "*.[cC][sS][pP][rR][oO][jJ]",
            "*.[tT][sS]",
            ".github/workflows/",
            "[pP][aA][cC][kK][aA][gG][eE].[jJ][sS][oO][nN]",
            "vendor/",
        ]
    );
}
