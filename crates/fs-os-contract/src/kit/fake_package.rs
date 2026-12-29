//! The fake package system.
//!
//! Pattern: Test double - a package system with a few installed names, and one that cannot be asked.

use std::collections::BTreeMap;

use crate::OsRefusal;
use crate::Presence;
use fs_core_value::CheckedName as _;
use fs_core_value::PackageName;

use crate::{
    InstalledList, InstalledPackage, Launch, Origin, PackageSystem, PackageSystemName, PackageWork,
    Prepared, Reach,
};

/// Pattern: Test double - a [`PackageSystem`] over a map of installed names.
// each flag is one switch of a test double (a mutant the rows must catch), not a state
#[allow(clippy::struct_excessive_bools)]
pub struct FakePackageSystem {
    name: PackageSystemName,
    installed: BTreeMap<String, String>,
    askable: bool,
    guesses_absent: bool,
    work: Option<PackageWork>,
    guesses_idle: bool,
    origins: BTreeMap<String, Origin>,
    launches: BTreeMap<String, Launch>,
    guesses_known: bool,
    reach: Reach,
    lists_when_away: bool,
}

impl FakePackageSystem {
    /// A system `name` that can be asked and has `installed` (name, version).
    #[must_use]
    pub fn new(name: PackageSystemName, installed: &[(&str, &str)]) -> Self {
        Self {
            name,
            installed: installed
                .iter()
                .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
                .collect(),
            askable: true,
            guesses_absent: false,
            work: None,
            guesses_idle: false,
            origins: BTreeMap::new(),
            launches: BTreeMap::new(),
            guesses_known: false,
            reach: Reach::Away,
            lists_when_away: false,
        }
    }

    /// The same system, but its program fails: it cannot be asked.
    #[must_use]
    pub fn unaskable(mut self) -> Self {
        self.askable = false;
        self
    }

    /// The same system, whose lock reads as `work` (without this call it says nothing: the trait default, `Unknown`).
    #[must_use]
    pub fn with_work(mut self, work: PackageWork) -> Self {
        self.work = Some(work);
        self
    }

    /// The same system, whose database records `origin` for `name` (without this call it says nothing: the trait default).
    #[must_use]
    pub fn with_origin(mut self, name: &str, origin: Origin) -> Self {
        self.origins.insert(name.to_owned(), origin);
        self
    }

    /// The same system, which finds `launch` among the files of `name`.
    #[must_use]
    pub fn with_launch(mut self, name: &str, launch: Launch) -> Self {
        self.launches.insert(name.to_owned(), launch);
        self
    }

    /// The same system, which reaches `reach` of the installed names (without this call it reaches nothing: the trait default, `Away`).
    /// With `OursOnly` it lists only the names it has an origin recorded for.
    #[must_use]
    pub fn with_reach(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// The MUTANT the row L1 must catch: the system says `Away` and lists all the same.
    #[must_use]
    pub fn listing_when_away(mut self) -> Self {
        self.lists_when_away = true;
        self
    }

    /// The MUTANT the row K16 must catch: a name nothing is recorded for is answered with a signer (it reads as known).
    #[must_use]
    pub fn guessing_known(mut self) -> Self {
        self.guesses_known = true;
        self
    }

    /// The MUTANT the row K11 must catch: a lock that cannot be read is answered `Idle`.
    #[must_use]
    pub fn guessing_idle(mut self) -> Self {
        self.guesses_idle = true;
        self
    }

    /// The MUTANT the row K8 must catch: "cannot ask" is answered `Absent`.
    #[must_use]
    pub fn guessing_absent(mut self) -> Self {
        self.guesses_absent = true;
        self
    }
}

impl PackageSystem for FakePackageSystem {
    fn name(&self) -> &PackageSystemName {
        &self.name
    }

    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        if !self.askable {
            return if self.guesses_absent {
                Ok(Presence::Absent)
            } else {
                Err(OsRefusal::forbidden("the package system cannot be asked"))
            };
        }
        Ok(self
            .installed
            .get(name.as_str())
            .map_or(Presence::Absent, |version| Presence::present(version)))
    }

    fn prepare<'a>(
        &'a self,
        _name: &PackageName,
        _bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        Err(OsRefusal::forbidden("the fake prepares nothing"))
    }

    fn at_work(&self) -> PackageWork {
        match self.work {
            Some(PackageWork::Unknown) | None if self.guesses_idle => PackageWork::Idle,
            Some(work) => work,
            None => PackageWork::Unknown,
        }
    }

    fn remove(&self, _name: &PackageName, _root: crate::RootRun<'_>) -> Result<(), OsRefusal> {
        Err(OsRefusal::forbidden("the fake removes nothing"))
    }

    fn origin(&self, name: &PackageName) -> Result<Origin, OsRefusal> {
        if !self.askable {
            return Err(OsRefusal::cannot_prove(
                "the package system cannot be asked",
            ));
        }
        match self.origins.get(name.as_str()) {
            Some(origin) => Ok(origin.clone()),
            None if self.guesses_known => Ok(Origin::Known {
                signatures: Vec::new(),
                repo: crate::RepoId::parse("guessed"),
            }),
            None => Ok(Origin::Unknown),
        }
    }

    fn launchable(&self, name: &PackageName) -> Result<Option<Launch>, OsRefusal> {
        if !self.askable {
            return Err(OsRefusal::cannot_prove(
                "the package system cannot be asked",
            ));
        }
        Ok(self.launches.get(name.as_str()).cloned())
    }

    fn reach(&self) -> Reach {
        self.reach
    }

    fn list_installed(&self) -> Result<InstalledList, OsRefusal> {
        if !self.askable {
            return Err(OsRefusal::cannot_prove(
                "the package system cannot be asked",
            ));
        }
        if self.reach == Reach::Away && !self.lists_when_away {
            return Err(OsRefusal::unsupported(
                "package.list",
                "this system lists no installed packages",
            ));
        }
        let ours_only = matches!(self.reach, Reach::OursOnly(_));
        let records: Vec<InstalledPackage> = self
            .installed
            .iter()
            .filter(|(name, _)| !ours_only || self.origins.contains_key(*name))
            .filter_map(|(name, version)| {
                let origin = self.origins.get(name).cloned().unwrap_or(Origin::Unknown);
                InstalledPackage::new(PackageName::parse(name).ok()?, version, origin, Vec::new())
                    .ok()
            })
            .collect();
        InstalledList::new(records)
    }
}
