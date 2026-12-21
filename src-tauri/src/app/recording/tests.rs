use super::helper::HelperLine;

#[test]
fn parses_helper_lines() {
    let lines = [
        r#"{"t":"started","sampleRate":16000}"#,
        r#"{"t":"level","me":0.5,"them":0.25}"#,
        r#"{"t":"stopped","durationMs":1200}"#,
    ];
    let parsed: Vec<HelperLine> = lines.iter().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(parsed[1], HelperLine::Level { me: 0.5, them: 0.25 });
    assert_eq!(parsed[2], HelperLine::Stopped { duration_ms: 1200 });
}

#[cfg(unix)]
#[test]
fn drives_a_fake_helper() {
    use super::helper::{read_lines, spawn};
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("fake-capture");
    std::fs::write(
        &bin,
        "#!/bin/sh\necho '{\"t\":\"started\",\"sampleRate\":16000}'\n\
         echo '{\"t\":\"level\",\"me\":0.4,\"them\":0.1}'\n\
         read line\n: > \"$3/me.wav\"; : > \"$3/them.wav\"\n\
         echo '{\"t\":\"stopped\",\"durationMs\":10}'\n",
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let dir = tmp.path().join("rec");
    std::fs::create_dir_all(&dir).unwrap();

    let mut child = spawn(&bin, &dir).unwrap();
    let stdout = child.stdout.take().unwrap();
    child.stdin.take().unwrap().write_all(b"stop\n").unwrap();
    let mut seen = Vec::new();
    read_lines(stdout, |l| seen.push(l));
    assert!(child.wait().unwrap().success());
    assert_eq!(seen.len(), 3);
    assert!(dir.join("them.wav").exists());
}
