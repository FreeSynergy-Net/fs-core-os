//! Rows of the install plan: the closed grammar, the typed values and the id.
//!
//! Pattern: Table of rows (one row per refusal of the grammar).

use super::*;

fn plan_text(step: &str) -> String {
    format!(
        "format = \"fs-install-plan/2\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nuser = \"unix:1000\"\nboot = \"boot1\"\nexpires = 600\n\n[[step]]\n{step}"
    )
}

const INSTALL: &str = "kind = \"install\"\nsystem = \"rpm\"\nname = \"htop\"\nversion = \"3.3.0\"\ndigest = \"00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\"\nsize = 4096\nstaged = \"htop-3.3.0.rpm\"\n";

fn refused(text: &str) -> PlanRefusal {
    InstallPlan::parse(text.as_bytes()).expect_err("must be refused")
}

#[test]
fn an_install_and_a_remove_read_and_write_back_the_same() {
    let text = format!(
        "{}\n[[step]]\nkind = \"remove\"\nsystem = \"rpm\"\nname = \"nano\"\n",
        plan_text(INSTALL)
    );
    let plan = InstallPlan::parse(text.as_bytes()).expect("a plan");
    assert_eq!(plan.steps().len(), 2);
    assert_eq!(plan.boot().as_str(), "boot1");
    assert_eq!(plan.expires().elapsed().as_secs(), 600);
    assert_eq!(InstallPlan::parse(&plan.to_bytes()), Ok(plan));
}

#[test]
fn an_unknown_key_kind_or_system_refuses_the_whole_plan() {
    assert_eq!(
        refused(&plan_text(&format!("{INSTALL}flag = \"-y\"\n"))),
        PlanRefusal::UnknownKey
    );
    assert_eq!(
        refused(&plan_text(&INSTALL.replace("install", "purge"))),
        PlanRefusal::UnknownWord
    );
    assert_eq!(
        refused(&plan_text(&INSTALL.replace("rpm\"\nname", "deb\"\nname"))),
        PlanRefusal::UnknownWord
    );
    assert_eq!(
        refused(&format!("{}extra = 1\n", plan_text(INSTALL))),
        PlanRefusal::UnknownKey
    );
}

#[test]
fn a_field_of_another_kind_is_refused() {
    let remove = "kind = \"remove\"\nsystem = \"rpm\"\nname = \"nano\"\nversion = \"1.0.0\"\n";
    assert_eq!(refused(&plan_text(remove)), PlanRefusal::NotForKind);
}

#[test]
fn a_name_outside_the_grammar_is_refused() {
    for bad in ["-rf", "../x", "a b", "", "a/b"] {
        let step = INSTALL.replace("name = \"htop\"", &format!("name = \"{bad}\""));
        assert_eq!(
            refused(&plan_text(&step)),
            PlanRefusal::Bad("name"),
            "{bad:?}"
        );
    }
    let long = "a".repeat(300);
    let step = INSTALL.replace("name = \"htop\"", &format!("name = \"{long}\""));
    assert_eq!(refused(&plan_text(&step)), PlanRefusal::Bad("name"));
}

#[test]
fn a_staged_name_is_a_name_never_a_path() {
    for bad in [
        "/etc/passwd",
        "../x.rpm",
        "a/b.rpm",
        ".hidden",
        "-x.rpm",
        "a..b",
        "",
    ] {
        let step = INSTALL.replace("htop-3.3.0.rpm", bad);
        assert_eq!(
            refused(&plan_text(&step)),
            PlanRefusal::Bad("staged"),
            "{bad:?}"
        );
    }
}

#[test]
fn a_wrong_format_a_duplicate_key_and_no_steps_are_refused() {
    assert_eq!(
        refused(&plan_text(INSTALL).replace("plan/2", "plan/1")),
        PlanRefusal::Format
    );
    assert_eq!(
        refused(&plan_text(INSTALL).replace("expires = 600", "expires = 600\nnonce = \"x\"")),
        PlanRefusal::NotToml
    );
    assert_eq!(
        refused(
            "format = \"fs-install-plan/2\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nuser = \"unix:1000\"\nboot = \"b\"\nexpires = 1\n"
        ),
        PlanRefusal::NoSteps
    );
}

#[test]
fn too_many_steps_and_too_many_bytes_are_refused() {
    let many = (0..=MAX_STEPS).fold(String::new(), |mut text, _| {
        text.push_str("\n[[step]]\n");
        text.push_str(INSTALL);
        text
    });
    let head = "format = \"fs-install-plan/2\"\nnonce = \"000102030405060708090a0b0c0d0e0f\"\nuser = \"unix:1000\"\nboot = \"b\"\nexpires = 1\n";
    assert_eq!(refused(&format!("{head}{many}")), PlanRefusal::TooManySteps);
    assert_eq!(
        InstallPlan::parse(&vec![b' '; MAX_PLAN_BYTES + 1]),
        Err(PlanRefusal::TooBig)
    );
    assert_eq!(InstallPlan::parse(&[0xff, 0xfe]), Err(PlanRefusal::NotText));
}

#[test]
fn a_changed_bit_is_another_plan_id() {
    let first = InstallPlan::parse(plan_text(INSTALL).as_bytes())
        .expect("a plan")
        .to_bytes();
    let mut second = first.clone();
    let at = second.iter().position(|b| *b == b'6').expect("a digit");
    second[at] = b'7';
    assert_ne!(
        crate::PlanId::of_plan(&first),
        crate::PlanId::of_plan(&second)
    );
}

#[test]
fn a_nonce_is_32_lower_case_hex_only() {
    assert!(PlanNonce::from_hex("000102030405060708090a0b0c0d0e0f").is_some());
    assert!(PlanNonce::from_hex("000102030405060708090A0B0C0D0E0F").is_none());
    assert!(PlanNonce::from_hex("00").is_none());
    assert!(PlanNonce::from_hex("--help").is_none());
}

#[test]
fn the_user_of_a_plan_is_a_user_text_and_nothing_else() {
    let plan = InstallPlan::parse(plan_text(INSTALL).as_bytes()).expect("a plan");
    assert_eq!(plan.user(), &crate::UserId::from_unix_uid(1000));
    for bad in ["root", "unix:0100", "1000", "", "sid:zz"] {
        let text = plan_text(INSTALL).replace("unix:1000", bad);
        assert_eq!(refused(&text), PlanRefusal::Bad("user"), "{bad:?}");
    }
    let without = plan_text(INSTALL).replace("user = \"unix:1000\"\n", "");
    assert_eq!(refused(&without), PlanRefusal::Missing("user"));
}

#[test]
fn an_install_names_its_size_and_a_remove_may_not() {
    let without = INSTALL.replace("size = 4096\n", "");
    assert_eq!(refused(&plan_text(&without)), PlanRefusal::Missing("size"));
    for bad in ["0", "-5", "\"4096\"", "1.5"] {
        let step = INSTALL.replace("size = 4096", &format!("size = {bad}"));
        assert_eq!(
            refused(&plan_text(&step)),
            PlanRefusal::Bad("size"),
            "{bad:?}"
        );
    }
    let remove = "kind = \"remove\"\nsystem = \"rpm\"\nname = \"nano\"\nsize = 5\n";
    assert_eq!(refused(&plan_text(remove)), PlanRefusal::NotForKind);
}
