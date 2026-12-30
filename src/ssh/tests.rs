use super::*;

#[test]
fn parses_only_ssh_log_levels() {
    assert_eq!("".parse::<LogLevel>().unwrap().to_string(), "ERROR");

    for level in [
        "QUIET", "FATAL", "ERROR", "INFO", "VERBOSE", "DEBUG", "DEBUG1", "DEBUG2", "DEBUG3",
    ] {
        assert_eq!(
            level
                .to_lowercase()
                .parse::<LogLevel>()
                .unwrap()
                .to_string(),
            level
        );
    }

    for invalid in ["TRACE", "DEBUG4", "INFO extra"] {
        assert!(invalid.parse::<LogLevel>().is_err());
    }
}

#[test]
fn rejects_missing_pins() {
    for keys in ["", "  ", "# comment\r\n"] {
        assert!(host_keys(keys, "server", 22).is_err());
    }
}

#[test]
fn normalizes_bare_keys_and_keeps_complete_lines() {
    let keys = "# header\r\nssh-ed25519 key\r\nother ssh-rsa key\n";

    assert_eq!(
        host_keys(keys, "server", 22).unwrap(),
        "server ssh-ed25519 key\nother ssh-rsa key\n"
    );

    assert_eq!(
        host_keys("ecdsa-sha2-nistp256 key", "::1", 2222).unwrap(),
        "[::1]:2222 ecdsa-sha2-nistp256 key\n"
    );
}

#[test]
fn validates_host_before_building_destination() {
    assert_eq!(hostname("[2001:db8::1]").unwrap(), "2001:db8::1");
    assert_eq!(hostname("example.org").unwrap(), "example.org");

    for host in ["", "-host", "bad host", "a@b", "host:path", "[bad:ip]"] {
        assert!(hostname(host).is_err());
    }
}

#[test]
fn validates_remote_user_without_rejecting_domains() {
    assert!(validate_user("deploy@example.org").is_ok());

    for user in ["", "-user", "two words", "user:host", "user/name", "user\n"] {
        assert!(validate_user(user).is_err());
    }
}

#[test]
fn accepts_spaces_but_rejects_empty_or_ambiguous_remote_paths() {
    assert!(validate_path("/remote folder/").is_ok());

    for path in ["", "  ", ":module", "remote\npath", "remote\rpath"] {
        assert!(validate_path(path).is_err());
    }
}
