use super::*;

fn file(pack: &IconPack, path: &str) -> (String, Color) {
    let icon = pack.file_icon(path.as_ref());
    let svg = str::from_utf8(icon.svg).unwrap();
    assert!(svg.contains("<svg"), "{path}");
    (icon.name.to_owned(), icon.color)
}

fn folder(pack: &IconPack, path: &str, is_open: bool) -> Option<(String, Color)> {
    let icon = pack.folder_icon(path.as_ref(), is_open)?;
    Some((icon.name.to_owned(), icon.color))
}

#[test]
fn every_pack_loads_and_picks_icons() {
    for name in IconPack::available() {
        assert_eq!(IconPack::load(&name).unwrap().name(), name);
    }
    let packs = ["atom-material", "file-icons", "onlycode", "plain"];
    assert!(
        packs
            .map(String::from)
            .iter()
            .all(|name| IconPack::available().contains(name))
    );
    assert!(IconPack::load("missing").is_err());
    let [material, file_icons, onlycode, plain] = packs.map(|name| IconPack::load(name).unwrap());

    assert_eq!(file(&plain, "main.rs"), ("file".into(), Color::Inherited));
    assert_eq!(folder(&plain, ".git", false), None);

    let expected = [
        ("main.rs", "rust"),
        ("MAIN.RS", "rust"),
        ("Cargo.toml", "package"),
        ("deny.toml", "toml"),
        ("app.test.js", "test-js"),
        ("app.js", "js"),
        ("handler_test.go", "test-go"),
        ("Dockerfile.dev", "docker"),
        ("docker-compose", "docker"),
        ("README.md", "book"),
        ("é.md", "markdown"),
        ("unknown", "text"),
        ("", "text"),
    ];
    for (path, name) in expected {
        assert_eq!(file(&file_icons, path).0, name, "{path}");
    }
    assert_eq!(file(&file_icons, "main.rs").1, Color::Tint(0x8f5536));

    let expected = [
        (".git", Some("git")),
        ("backup.git", Some("git")),
        ("node_modules", Some("node")),
        ("src", Some("code")),
        ("unknown", None),
        ("main.rs", None),
    ];
    for (path, name) in expected {
        let icon = folder(&file_icons, path, true).map(|(name, _)| name);
        assert_eq!(icon.as_deref(), name, "{path}");
    }

    let expected = [
        ("src/main.rs", "rust"),
        ("ci.yml", "yaml"),
        (".github/ci.yml", "githubActions"),
        ("user.service.ts", "angularservice"),
        ("mocks/user.service.ts", "mockfiles"),
        ("mocks/x.tf.json", "mockfiles"),
        ("x.tf.json", "terraform"),
        ("tests/x.component.ts", "angularcomponent"),
        ("unknown", "file"),
    ];
    for (path, name) in expected {
        assert_eq!(file(&material, path), (name.into(), Color::Original));
    }
    let expected = [
        ("src", false, "folder-src"),
        ("src", true, "folder-src-open"),
        ("unknown", false, "folder-folder"),
        ("unknown", true, "folder-folder-open"),
    ];
    for (path, is_open, name) in expected {
        let icon = folder(&material, path, is_open);
        assert_eq!(icon, Some((name.into(), Color::Original)));
    }

    let expected = [
        ("main.rs", "rust"),
        ("Cargo.toml", "cargo"),
        ("Cargo.lock", "cargo-lock"),
        ("go.sum", "go-module-lock"),
        ("other.lock", "lock"),
        ("other.toml", "toml"),
        ("button.test.tsx", "test-react"),
        (".env.production.local", "env"),
        ("vite.config.ts", "vite"),
        ("deploy.ts", "typescript"),
        ("unknown.zzz", "file"),
    ];
    for (path, name) in expected {
        assert_eq!(file(&onlycode, path), (name.into(), Color::Original));
    }
    let expected = [
        ("src", false, "folder-src"),
        ("src", true, "folder-src-open"),
        (".github", false, "folder-github"),
        (".github/actions", false, "folder-actions"),
        (".github/workflows", false, "folder-workflows"),
        ("out", false, "folder-dist"),
        ("__tests__", false, "folder-tests"),
        ("payment-service", false, "folder-services"),
        ("chapter-12", false, "folder-books"),
        ("Téléchargements", false, "folder-downloads"),
        ("unknown", true, "folder-open"),
    ];
    for (path, is_open, name) in expected {
        let icon = folder(&onlycode, path, is_open);
        assert_eq!(icon, Some((name.into(), Color::Original)));
    }
    let mut drawings = HashMap::new();
    for (name, svg) in &onlycode.svgs {
        assert_eq!(drawings.insert(svg, name), None, "{name} is drawn twice");
    }
}

#[test]
fn colors_are_named_or_hexadecimal() {
    let colors = HashMap::from([("rust".to_owned(), "#8f5536".to_owned())]);
    assert_eq!(manifest::parse_color("rust", &colors).unwrap(), 0x8f5536);
    assert_eq!(manifest::parse_color("#010203", &colors).unwrap(), 0x010203);
    for unknown in ["blue", "#blue00x", "#fff"] {
        assert!(manifest::parse_color(unknown, &colors).is_err());
    }
}

#[test]
fn rules_ignore_case() {
    let manifest =
        br#"{"default": {"icon": "a"}, "files": [{"icon": "b", "names": ["Dockerfile"]}]}"#;
    let rules = rules::Rules::new(&Manifest::parse(manifest).unwrap().files);
    assert_eq!(rules.find("", "dockerfile"), Some(0));
}
