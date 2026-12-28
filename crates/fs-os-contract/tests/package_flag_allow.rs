//! A root command is built only from flag words that are on the closed list of ITS tool: a package tool turns options into commands of its
//! own, so a word the kinds do not need is refused when the run is built, and a tool that is not listed takes no flag at all.
//!
//! Pattern: Table of cases per tool - the needed set passes, and each dangerous option the tool has is refused.
#![cfg(all(unix, fs_os_fake))]

use std::path::Path;

use fs_os_contract::{ALLOWED_FLAGS, Argument, ElevatedRun, OsRefusalKind, RepoId, TrustedTool};
use fs_core_value::{CheckedName as _, PackageName};

fn run(tool: &str, flags: &[&'static str]) -> Result<ElevatedRun, fs_os_contract::OsRefusal> {
    let tool = TrustedTool::made_up_for_kit(Path::new(tool));
    let mut arguments: Vec<Argument> = flags.iter().copied().map(Argument::Flag).collect();
    arguments.push(Argument::EndOfOptions);
    arguments.push(Argument::Package(
        PackageName::parse("tasks").expect("a name"),
    ));
    ElevatedRun::new(tool, arguments)
}

#[test]
fn the_flags_the_dnf_kind_needs_pass() {
    let needed = [
        "install",
        "-y",
        "--setopt=metadata_expire=never",
        "--setopt=install_weak_deps=False",
        "--setopt=*.gpgkey=",
        "--setopt=*.gpgcheck=1",
        "--setopt=localpkg_gpgcheck=1",
    ];
    assert!(run("/usr/bin/dnf5", &needed).is_ok());
    assert!(run("/usr/bin/dnf5", &["remove", "-y"]).is_ok());
}

#[test]
fn the_flags_the_apt_kind_needs_pass() {
    assert!(run("/usr/bin/apt-get", &["install", "-y", "--no-remove"]).is_ok());
    assert!(run("/usr/bin/apt-get", &["remove", "-y"]).is_ok());
}

#[test]
fn an_option_that_turns_into_a_root_command_is_refused_for_every_tool() {
    let cases: [(&str, &[&'static str]); 10] = [
        (
            "/usr/bin/apt-get",
            &["-o", "APT::Update::Pre-Invoke::=reboot"],
        ),
        ("/usr/bin/apt-get", &["-c", "/home/x/apt.conf"]),
        ("/usr/bin/apt-get", &["--option=Dir=/x"]),
        ("/usr/bin/dnf5", &["--setopt=plugins=1"]),
        ("/usr/bin/dnf5", &["--setopt=gpgcheck=0"]),
        ("/usr/bin/dnf5", &["--config=/home/x/dnf.conf"]),
        ("/usr/bin/dnf5", &["--installroot=/x"]),
        ("/usr/bin/dnf5", &["--disablerepo"]),
        ("/usr/bin/rpm", &["--eval"]),
        ("/usr/bin/rpm", &["--define", "x y", "--macros=/x"]),
    ];
    for (tool, flags) in cases {
        let refused = run(tool, flags).unwrap_err();
        assert_eq!(refused.kind(), OsRefusalKind::Forbidden, "{tool} {flags:?}");
    }
}

#[test]
fn a_tool_that_is_not_listed_takes_no_flag_but_still_takes_a_package() {
    for tool in [
        "/usr/bin/pacman",
        "/usr/bin/dpkg",
        "/usr/bin/rpm",
        "/usr/bin/pkexec",
    ] {
        assert!(run(tool, &["-y"]).is_err(), "{tool}");
        assert!(run(tool, &[]).is_ok(), "{tool}");
    }
}

#[test]
fn a_word_of_one_tool_is_refused_for_the_other() {
    assert!(run("/usr/bin/apt-get", &["--setopt=install_weak_deps=False"]).is_err());
    assert!(run("/usr/bin/dnf5", &["--no-remove"]).is_err());
}

#[test]
fn a_repository_is_switched_off_only_for_dnf5() {
    let repo = || Argument::DisableRepo(RepoId::parse("fedora").expect("an id"));
    let build = |tool: &str| {
        ElevatedRun::new(
            TrustedTool::made_up_for_kit(Path::new(tool)),
            vec![Argument::Flag("install"), repo(), Argument::EndOfOptions],
        )
    };
    assert!(build("/usr/bin/dnf5").is_ok());
    assert!(build("/usr/bin/apt-get").is_err());
}

#[test]
fn the_list_names_exactly_the_two_tools_and_no_word_with_an_equals_sign_outside_setopt() {
    let tools: Vec<&str> = ALLOWED_FLAGS.iter().map(|(tool, _)| *tool).collect();
    assert_eq!(tools, ["dnf5", "apt-get"]);
    for (_, words) in ALLOWED_FLAGS {
        for word in *words {
            assert!(
                !word.contains('=') || word.starts_with("--setopt="),
                "{word}"
            );
        }
    }
}
