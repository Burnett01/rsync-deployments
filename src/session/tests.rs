use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
fn session_owns_a_private_directory_and_removes_it_on_drop() {
    let session = Session::new().unwrap();
    let dir = session.directory().to_owned();
    let permissions = fs::metadata(&dir).unwrap().permissions();

    assert_eq!(permissions.mode() & 0o777, 0o700);
    assert!(Session::new().is_err());

    fs::write(format!("{dir}/known_hosts"), "test").unwrap();
    drop(session);

    assert!(!std::path::Path::new(&dir).exists());
}
