//! Rows of the folder owner values: only the shape of an ordinary account is an owner of a module's folder.
//!
//! Pattern: Table of rows over the value constructors.

use fs_core_os::{FolderOwner, OsAccount, RefusedReason};

#[test]
fn root_is_never_an_account() {
    assert_eq!(OsAccount::unix(0), Err(RefusedReason::WrongKind));
    assert_eq!(OsAccount::unix(1001).map(|a| a.unix_uid()), Ok(Some(1001)));
}

#[test]
fn the_no_user_value_and_nobody_are_never_an_account() {
    assert_eq!(OsAccount::unix(65534), Err(RefusedReason::WrongKind));
    assert_eq!(OsAccount::unix(u32::MAX), Err(RefusedReason::WrongKind));
}

#[test]
fn the_built_in_windows_accounts_are_refused_whatever_the_spelling() {
    for sid in [
        "S-1-5-18",
        "S-1-5-19",
        "S-1-5-20",
        "S-1-5-32-544",
        "S-1-5-32-551",
        "S-1-5-32-0544",
        "S-1-5-018",
        "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
        "S-1-1-0",
        "S-1-5-11",
        "S-1-5-21-1-2-3-500",
        "S-1-5-21-1-2-3-999",
        "S-1-5-21-1-2-3-01001",
        "S-1-5-21-01-2-3-1001",
        "S-1-5-21-1-2-3-4294967296",
        "S-1-5-21-1-2-1001",
        "S-1-5-21-1-2-3-4-1001",
    ] {
        assert_eq!(
            OsAccount::windows_sid(sid),
            Err(RefusedReason::WrongKind),
            "{sid}"
        );
    }
}

#[test]
fn a_text_that_is_no_sid_is_refused() {
    for text in [
        "",
        "S-1",
        "S--1-5",
        "S-1-5-x",
        "X-1-5-21-1-2-3-1001",
        "S-1-5-21-1-2-3-1001 ",
        "s-1-5-21-1-2-3-1001",
    ] {
        assert!(OsAccount::windows_sid(text).is_err(), "{text:?}");
    }
}

#[test]
fn a_user_sid_is_an_account_and_reads_back() {
    let account = OsAccount::windows_sid("S-1-5-21-111-222-333-1001").expect("a user sid");
    assert_eq!(
        account.windows_sid_text(),
        Some("S-1-5-21-111-222-333-1001")
    );
    assert_eq!(account.unix_uid(), None);
    assert_ne!(FolderOwner::ThisUser, FolderOwner::Account(account));
}
