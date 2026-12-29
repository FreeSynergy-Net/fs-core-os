//! Security rows of the install step an order answers (the rows that replace the rows of the argument list of the elevated run: a plan has
//! no argument list, so the typed check moves to the step and to the grammar of the plan file).
//!
//! Pattern: Test (rows over `Order::install_step` and the canonical bytes of an `InstallPlan`).

use fs_core_os::{
    Fingerprint, InstallPlan, Order, OsRefusalKind, PlanNonce, PlanRefusal, PlanStep, PlanSystem,
    Staged,
};
use fs_core_time::{BootId, Ticks};
use fs_core_value::{CheckedName as _, PackageName, Version};
use sha2::{Digest as _, Sha256};

fn staged(bytes: &[u8]) -> Staged {
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    Staged::new(
        bytes.to_vec(),
        &digest,
        Fingerprint::parse(&"ab".repeat(20)).expect("a fingerprint"),
    )
    .expect("the digest of exactly these bytes")
}

fn step_of(bytes: &[u8]) -> Result<PlanStep, fs_core_os::OsRefusal> {
    let tasks = PackageName::parse("tasks").unwrap();
    let held = staged(bytes);
    Order::new(&tasks, Version::parse("1.0.0").unwrap(), &held, "").install_step(PlanSystem::Rpm)
}

#[test]
fn the_step_carries_the_digest_and_the_size_of_exactly_the_staged_bytes() {
    let PlanStep::Install { digest, size, .. } = step_of(b"tasks|1.0.0").unwrap() else {
        panic!("an install step");
    };
    let expected: [u8; 32] = Sha256::digest(b"tasks|1.0.0").into();
    assert_eq!(digest.as_bytes(), &expected);
    assert_eq!(size, 11);
}

#[test]
fn the_staged_file_of_a_step_is_a_plain_name_made_of_the_digest_never_a_path() {
    let PlanStep::Install { digest, staged, .. } = step_of(b"tasks|1.0.0").unwrap() else {
        panic!("an install step");
    };
    assert_eq!(staged.as_str(), format!("{digest}.rpm"));
    assert!(!staged.as_str().contains('/'));
    assert!(!staged.as_str().starts_with(['.', '-']));
}

#[test]
fn an_empty_staged_file_makes_no_step() {
    assert_eq!(step_of(b"").unwrap_err().kind(), OsRefusalKind::Forbidden);
}

#[test]
fn the_step_of_an_order_survives_the_plan_file_and_nothing_else_comes_out() {
    let step = step_of(b"tasks|1.0.0").unwrap();
    let nonce = PlanNonce::from_bytes([7; 16]);
    let user = fs_core_os::UserId::from_text("unix:1000").expect("a user");
    let boot = BootId::parse("00000000000000000000000000000001").expect("a boot");
    let expires = Ticks::since_boot(std::time::Duration::from_secs(60));
    let plan = InstallPlan::new(nonce, user, boot, expires, vec![step.clone()]).unwrap();
    let again = InstallPlan::parse(&plan.to_bytes()).unwrap();
    assert_eq!(again.steps(), [step]);
}

#[test]
fn a_flag_word_is_an_unknown_key_of_the_plan_file_never_an_argument() {
    let step = step_of(b"tasks|1.0.0").unwrap();
    let nonce = PlanNonce::from_bytes([7; 16]);
    let user = fs_core_os::UserId::from_text("unix:1000").expect("a user");
    let boot = BootId::parse("00000000000000000000000000000001").expect("a boot");
    let expires = Ticks::since_boot(std::time::Duration::from_secs(60));
    let plan = InstallPlan::new(nonce, user, boot, expires, vec![step]).unwrap();
    let text = String::from_utf8(plan.to_bytes()).unwrap();
    for extra in [
        "flags = \"--nogpgcheck\"\n",
        "args = [\"--installroot=/x\"]\n",
        "repo = \"evil\"\n",
    ] {
        let told = InstallPlan::parse(format!("{text}{extra}").as_bytes());
        assert!(
            matches!(told, Err(PlanRefusal::UnknownKey | PlanRefusal::NotToml)),
            "{extra}: {told:?}"
        );
    }
}
