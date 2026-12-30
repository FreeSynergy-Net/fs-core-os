//! Rows of the folder owner values: the powerful accounts can never be the owner of a module's folder.
//!
//! Pattern: Table of rows over the value constructors.

use fs_core_os::{FolderOwner, OsAccount, RefusedReason};

#[test]
fn root_is_never_an_account() {
    assert_eq!(OsAccount::unix(0), Err(RefusedReason::WrongKind));
    assert_eq!(OsAccount::unix(1001).map(|a| a.unix_uid()), Ok(Some(1001)));
}

#[test]
fn the_powerful_windows_accounts_are_refused() {
    for sid in ["S-1-5-18", "S-1-5-19", "S-1-5-20", "S-1-5-32-544"] {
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
        "X-1-5-21-1",
        "S-1-5-21-1-2-3 ",
        &format!("S-1-5-{}", "9".repeat(100)),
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
