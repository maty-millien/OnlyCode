use super::*;

#[test]
fn opens_the_repository_unless_a_folder_is_requested() {
    let repository = Path::new(REPOSITORY);
    let default = folder_to_open(None, repository).unwrap();
    assert!(default.join("crates/onlycode/Cargo.toml").is_file());

    let requested = Some(PathBuf::from("/requested"));
    assert_eq!(folder_to_open(requested.clone(), repository), requested);

    let missing = repository.join("missing-folder");
    assert_eq!(folder_to_open(None, &missing), None);
}
