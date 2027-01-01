mod artifacts_common;

use artifacts_common::TempDir;
use offing::port::compat_check::evaluate::{
    domain_of, evaluate_facts, find_incompatibilities, find_incompatibilities_with_facts, key,
    rejection,
};
use offing::port::compat_check::support::{Repository, VersionFact};
use offing::port::infra_compat::gpu::{
    dockerfile_facts, evaluate_gpu, framework_pair, image_facts,
};
use offing::port::infra_compat::kubernetes::{evaluate_kubernetes, full, terraform_facts};
use offing::types::{IncompatibilityDomain, SourceLocation};

fn location(path: &str, line: f64) -> SourceLocation {
    SourceLocation {
        path: path.into(),
        line: Some(line),
        column: None,
        json_pointer: None,
    }
}

fn fact(
    purl: &str,
    version: &str,
    path: &str,
    line: f64,
    workspace: &str,
    is_line: bool,
) -> VersionFact {
    VersionFact {
        purl: purl.into(),
        version: version.into(),
        location: location(path, line),
        workspace: workspace.into(),
        line: is_line.then_some(true),
        build: None,
    }
}

#[test]
fn domain_of_classifies_each_compatibility_family() {
    assert_eq!(domain_of("pkg:npm/next"), IncompatibilityDomain::Javascript);
    assert_eq!(domain_of("pkg:pypi/django"), IncompatibilityDomain::Python);
    assert_eq!(
        domain_of("pkg:bioconductor/DESeq2"),
        IncompatibilityDomain::Bioconductor
    );
    assert_eq!(
        domain_of("pkg:generic/bioconductor"),
        IncompatibilityDomain::Bioconductor
    );
    assert_eq!(
        domain_of("pkg:maven/org.postgresql/postgresql"),
        IncompatibilityDomain::DatabaseDriver
    );
    assert_eq!(
        domain_of("pkg:maven/com.mysql/mysql-connector-j"),
        IncompatibilityDomain::DatabaseDriver
    );
    assert_eq!(
        domain_of("pkg:generic/gradle"),
        IncompatibilityDomain::BuildTool
    );
    assert_eq!(
        domain_of("pkg:maven/org.example/lib"),
        IncompatibilityDomain::BuildTool
    );
}

fn case(
    domain: IncompatibilityDomain,
    facts: &[VersionFact],
    runtime: &str,
    supported: &str,
    rejected: &str,
) {
    let supported_facts: Vec<VersionFact> = facts
        .iter()
        .map(|entry| {
            if entry.purl == runtime {
                VersionFact {
                    version: supported.into(),
                    ..entry.clone()
                }
            } else {
                entry.clone()
            }
        })
        .collect();
    assert!(
        evaluate_facts(&supported_facts).unwrap().is_empty(),
        "{domain:?} should accept {supported}"
    );
    let rejected_facts: Vec<VersionFact> = facts
        .iter()
        .map(|entry| {
            if entry.purl == runtime {
                VersionFact {
                    version: rejected.into(),
                    ..entry.clone()
                }
            } else {
                entry.clone()
            }
        })
        .collect();
    let found = evaluate_facts(&rejected_facts).unwrap();
    assert_eq!(found.len(), 1, "{domain:?} should reject {rejected}");
    assert_eq!(found[0].domain, domain);
    assert!(found[0].source.url.starts_with("https://"));
    assert!(!found[0].constraint.is_empty());
}

#[test]
fn compatibility_evaluation_handles_each_declared_family() {
    case(
        IncompatibilityDomain::Javascript,
        &[
            fact("pkg:npm/next", "15.0.0", "package.json", 2.0, ".", false),
            fact("pkg:generic/nodejs", "16", ".nvmrc", 1.0, ".", true),
        ],
        "pkg:generic/nodejs",
        "22",
        "16",
    );
    case(
        IncompatibilityDomain::Python,
        &[
            fact(
                "pkg:pypi/django",
                "5.0.1",
                "requirements.txt",
                1.0,
                ".",
                false,
            ),
            fact(
                "pkg:generic/python",
                "3.8",
                ".python-version",
                1.0,
                ".",
                true,
            ),
        ],
        "pkg:generic/python",
        "3.12",
        "3.8",
    );
    case(
        IncompatibilityDomain::DatabaseDriver,
        &[
            fact(
                "pkg:maven/org.postgresql/postgresql",
                "42.7.15",
                "pom.xml",
                1.0,
                ".",
                false,
            ),
            fact("pkg:generic/java", "7", ".java-version", 1.0, ".", true),
        ],
        "pkg:generic/java",
        "17",
        "7",
    );
    case(
        IncompatibilityDomain::BuildTool,
        &[
            fact(
                "pkg:generic/gradle",
                "8.5",
                "gradle/wrapper/gradle-wrapper.properties",
                1.0,
                ".",
                false,
            ),
            fact("pkg:generic/java", "25", ".java-version", 1.0, ".", true),
        ],
        "pkg:generic/java",
        "17",
        "25",
    );
    case(
        IncompatibilityDomain::Bioconductor,
        &[
            fact(
                "pkg:bioconductor/DESeq2",
                "1.44.0",
                "renv.lock",
                4.0,
                ".",
                false,
            ),
            fact("pkg:generic/r", "4.3.0", "renv.lock", 2.0, ".", false),
        ],
        "pkg:generic/r",
        "4.4.1",
        "4.3.0",
    );
}

#[test]
fn evaluation_skips_missing_sides_siblings_and_framework_tables() {
    let alone = evaluate_facts(&[fact(
        "pkg:npm/next",
        "15.0.0",
        "package.json",
        2.0,
        ".",
        false,
    )])
    .unwrap();
    assert!(alone.is_empty());
    let siblings = evaluate_facts(&[
        fact(
            "pkg:npm/next",
            "15.0.0",
            "web/package.json",
            2.0,
            "web",
            false,
        ),
        fact(
            "pkg:generic/nodejs",
            "16",
            "tools/.nvmrc",
            1.0,
            "tools",
            true,
        ),
    ])
    .unwrap();
    assert!(siblings.is_empty());

    let nearest = evaluate_facts(&[
        fact(
            "pkg:npm/next",
            "15.0.0",
            "app/package.json",
            2.0,
            "app",
            false,
        ),
        fact("pkg:generic/nodejs", "16", ".nvmrc", 1.0, ".", true),
        fact(
            "pkg:generic/nodejs",
            "22",
            "other/.nvmrc",
            1.0,
            "other",
            true,
        ),
    ])
    .unwrap();
    assert_eq!(nearest.len(), 1);
    assert_eq!(nearest[0].requires.version, "16");
    assert_eq!(key(&nearest[0]).split(' ').next(), Some("javascript"));

    let frameworks = evaluate_facts(&[
        fact(
            "pkg:pypi/torch",
            "2.4.0",
            "requirements.txt",
            1.0,
            ".",
            false,
        ),
        fact(
            "pkg:generic/nvidia/cuda",
            "12.1",
            "Dockerfile",
            1.0,
            ".",
            false,
        ),
    ])
    .unwrap();
    assert!(frameworks.is_empty());

    let no_rejection = rejection(
        &fact("pkg:npm/next", "15.0.0", "package.json", 2.0, ".", false),
        &fact("pkg:generic/nodejs", "22", ".nvmrc", 1.0, ".", true),
    )
    .unwrap();
    assert!(no_rejection.is_none());
}

#[test]
fn repository_evaluation_dedupes_and_sorts_by_the_stable_key() {
    let temp = TempDir::new("compat-repo");
    temp.write(
        "package.json",
        "{\n  \"dependencies\": {\"next\": \"15.0.0\"}\n}\n",
    );
    temp.write(".nvmrc", "16\n");
    let facts = vec![
        fact("pkg:npm/next", "15.0.0", "package.json", 2.0, ".", false),
        fact("pkg:generic/nodejs", "16", ".nvmrc", 1.0, ".", true),
        fact("pkg:npm/next", "15.0.0", "package.json", 2.0, ".", false),
    ];
    let found = find_incompatibilities_with_facts(&temp.text(), None, &facts).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].domain, IncompatibilityDomain::Javascript);
    assert_eq!(found[0].subject.location.path, "package.json");
    assert_eq!(found[0].requires.location.path, ".nvmrc");

    let error = find_incompatibilities(&temp.text(), None).unwrap_err();
    assert!(
        error
            .message
            .contains("collectVersionFacts is not wired yet")
    );
}

#[test]
fn gpu_facts_and_pairs_follow_the_ebb_tables() {
    let temp = TempDir::new("gpu");
    let file = offing::port::compat_check::support::RepositoryFile {
        path: "Dockerfile".into(),
        workspace: ".".into(),
        contents: "FROM pytorch/pytorch:2.4.0-cuda12.1-cudnn9-runtime\n".into(),
    };
    let facts = image_facts(&file, "pytorch/pytorch:2.4.0-cuda12.1-cudnn9-runtime", 1.0);
    assert_eq!(facts.len(), 2);
    assert_eq!(facts[0].purl, "pkg:pypi/torch");
    assert_eq!(facts[0].version, "2.4.0");
    assert_eq!(facts[0].build.as_deref(), Some("cu121"));
    assert_eq!(facts[1].purl, "pkg:generic/nvidia/cuda");
    assert_eq!(facts[1].version, "12.1");

    let dockerfile = offing::port::compat_check::support::RepositoryFile {
        path: "Dockerfile".into(),
        workspace: ".".into(),
        contents: "FROM pytorch/pytorch:2.4.0-cuda12.1-cudnn9-runtime\nRUN apt-get install -y nvidia-driver-450\n".into(),
    };
    let found = dockerfile_facts(&dockerfile);
    assert_eq!(found.len(), 3);
    assert_eq!(found[2].purl, "pkg:generic/nvidia/driver");
    assert_eq!(found[2].version, "450");
    assert_eq!(found[2].location.line, Some(2.0));

    let torch = facts[0].clone();
    let driver = found[2].clone();
    let pair = framework_pair(&torch, &driver).unwrap().unwrap();
    assert_eq!(pair.domain, IncompatibilityDomain::Gpu);
    assert_eq!(pair.subject.purl, "pkg:pypi/torch");
    assert_eq!(pair.subject.location, location("Dockerfile", 1.0));
    assert_eq!(pair.requires.location, location("Dockerfile", 2.0));

    let repository = Repository {
        root: temp.text(),
        paths: vec!["Dockerfile".into()],
    };
    temp.write("Dockerfile", &dockerfile.contents);
    let found = evaluate_gpu(&repository, &[]).unwrap();
    assert!(!found.is_empty());
    let torch_pair = found
        .iter()
        .find(|pair| pair.subject.purl == "pkg:pypi/torch")
        .expect("torch driver pair");
    assert_eq!(torch_pair.subject.location, location("Dockerfile", 1.0));
    assert_eq!(torch_pair.requires.location, location("Dockerfile", 2.0));

    temp.write(
        "Dockerfile",
        "FROM pytorch/pytorch:2.4.0-cuda12.1-cudnn9-runtime\n",
    );
    let unknown = evaluate_gpu(&repository, &[]).unwrap();
    assert!(unknown.is_empty());
}

#[test]
fn kubernetes_facts_and_skew_follow_the_ebb_table() {
    assert_eq!(full("1.36").as_deref(), Some("1.36.0"));
    assert_eq!(full("v1.30.4").as_deref(), Some("1.30.4"));
    assert_eq!(full("latest"), None);

    let cluster =
        "resource \"google_container_cluster\" \"main\" {\n  min_master_version = \"1.36\"\n}\n";
    let temp = TempDir::new("k8s");
    temp.write(
        "infra/main.tf",
        &format!(
            "{cluster}resource \"google_container_node_pool\" \"pool\" {{\n  version = \"1.30\"\n}}\n"
        ),
    );
    let repository = Repository {
        root: temp.text(),
        paths: vec!["infra/main.tf".into()],
    };
    let facts = terraform_facts(&offing::port::compat_check::support::RepositoryFile {
        path: "infra/main.tf".into(),
        workspace: "infra".into(),
        contents: std::fs::read_to_string(temp.path().join("infra/main.tf")).unwrap(),
    });
    assert_eq!(facts.len(), 2);
    assert_eq!(facts[0].purl, "pkg:generic/kube-apiserver");
    assert_eq!(facts[1].purl, "pkg:generic/kubelet");
    let found = evaluate_kubernetes(&repository).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].domain, IncompatibilityDomain::Kubernetes);
    assert_eq!(found[0].subject.location, location("infra/main.tf", 5.0));
    assert_eq!(found[0].requires.location, location("infra/main.tf", 2.0));
    assert!(found[0].source.url.contains("version-skew"));

    temp.write(
        "infra/main.tf",
        "resource \"google_container_cluster\" \"main\" {\n  min_master_version = \"1.36\"\n  node_version = \"1.30\"\n  version = \"1.30\"\n}\n",
    );
    let node_version_facts =
        terraform_facts(&offing::port::compat_check::support::RepositoryFile {
            path: "infra/main.tf".into(),
            workspace: "infra".into(),
            contents: std::fs::read_to_string(temp.path().join("infra/main.tf")).unwrap(),
        });
    assert_eq!(node_version_facts.len(), 2);
    assert_eq!(node_version_facts[0].purl, "pkg:generic/kube-apiserver");
    assert_eq!(node_version_facts[1].purl, "pkg:generic/kubelet");
    assert_eq!(node_version_facts[1].version, "1.30.0");
    assert_eq!(node_version_facts[1].location.line, Some(3.0));
    let skew = evaluate_kubernetes(&repository).unwrap();
    assert_eq!(skew.len(), 1);
    assert_eq!(skew[0].subject.purl, "pkg:generic/kubelet");

    temp.write(
        "infra/main.tf",
        "resource \"google_container_cluster\" \"main\" {\n  min_master_version = \"1.36\"\n  version = \"1.30\"\n}\n",
    );
    let ignored_control_plane_version =
        terraform_facts(&offing::port::compat_check::support::RepositoryFile {
            path: "infra/main.tf".into(),
            workspace: "infra".into(),
            contents: std::fs::read_to_string(temp.path().join("infra/main.tf")).unwrap(),
        });
    assert_eq!(ignored_control_plane_version.len(), 1);
    assert_eq!(
        ignored_control_plane_version[0].purl,
        "pkg:generic/kube-apiserver"
    );

    temp.write("infra/main.tf", cluster);
    let alone = evaluate_kubernetes(&repository).unwrap();
    assert!(alone.is_empty());

    let temp2 = TempDir::new("k8s-two");
    temp2.write("a/main.tf", cluster);
    temp2.write("b/main.tf", &cluster.replace("1.36", "1.30"));
    temp2.write("ci/Dockerfile", "FROM bitnami/kubectl:1.30\n");
    let two = Repository {
        root: temp2.text(),
        paths: vec![
            "a/main.tf".into(),
            "b/main.tf".into(),
            "ci/Dockerfile".into(),
        ],
    };
    assert!(evaluate_kubernetes(&two).unwrap().is_empty());
}

#[test]
fn text_facts_ignore_comments_and_long_lines() {
    let file = offing::port::compat_check::support::RepositoryFile {
        path: "ci.sh".into(),
        workspace: ".".into(),
        contents: "# bitnami/kubectl:1.30\nkindest/node:v1.31.1\n".into(),
    };
    let facts = offing::port::infra_compat::kubernetes::text_facts(&file);
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].version, "1.31.1");
    assert_eq!(facts[0].location.line, Some(2.0));

    let long = format!("{} bitnami/kubectl:1.30", "x".repeat(4097));
    let ignored = offing::port::infra_compat::kubernetes::text_facts(
        &offing::port::compat_check::support::RepositoryFile {
            path: "ci.sh".into(),
            workspace: ".".into(),
            contents: long,
        },
    );
    assert!(ignored.is_empty());
}
