//! Pattern: Test double - the pretended package system of `native_world`: a file that waits, and the `PackageSystem` over the shared
//! `World`. It answers steps and changes nothing: the run lives in the helper.

use std::sync::{Arc, Mutex};

use fs_core_os::{
    Order, OsRefusal, PackageSystem, PackageSystemName, PlanStep, PlanSystem, Prepared, Presence,
};
use fs_core_value::CheckedName as _;
use fs_core_value::{PackageName, Version};

use super::World;

#[derive(Clone)]
pub struct Pretend(pub Arc<Mutex<World>>);

pub struct File<'a> {
    pub of: &'a Pretend,
    pub text: String,
}

impl Drop for File<'_> {
    fn drop(&mut self) {
        let mut world = self.of.0.lock().unwrap();
        if !world.leaky {
            world.waiting -= 1;
        }
    }
}

impl Prepared for File<'_> {
    fn holds(&self) -> Result<(PackageName, Option<Version>), OsRefusal> {
        let (n, v) = self
            .text
            .split_once('|')
            .ok_or_else(|| OsRefusal::failed("unreadable"))?;
        let n = PackageName::parse(n).map_err(|_| OsRefusal::failed("unreadable"))?;
        Ok((n, Version::parse(v).ok()))
    }

    fn install(&self, order: &Order<'_>) -> Result<PlanStep, OsRefusal> {
        let mut world = self.of.0.lock().unwrap();
        world.installs += 1;
        if std::mem::take(&mut world.fail) {
            return Err(OsRefusal::failed("boom"));
        }
        order.install_step(PlanSystem::Rpm)
    }
}

impl PackageSystem for Pretend {
    fn name(&self) -> &PackageSystemName {
        static NAME: std::sync::OnceLock<PackageSystemName> = std::sync::OnceLock::new();
        NAME.get_or_init(|| PackageSystemName::parse("pretend").unwrap())
    }

    fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        let world = self.0.lock().unwrap();
        if world.mute {
            return Err(OsRefusal::failed("mute"));
        }
        Ok(world
            .installed
            .get(name.as_str())
            .map_or(Presence::Absent, |v| Presence::present(&v.to_string())))
    }

    fn prepare<'a>(
        &'a self,
        _name: &PackageName,
        bytes: &[u8],
    ) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        self.0.lock().unwrap().waiting += 1;
        Ok(Box::new(File {
            of: self,
            text: String::from_utf8_lossy(bytes).into_owned(),
        }))
    }

    fn remove(&self, name: &PackageName) -> Result<PlanStep, OsRefusal> {
        let mut world = self.0.lock().unwrap();
        world.removes += 1;
        if std::mem::take(&mut world.fail) {
            return Err(OsRefusal::failed("boom"));
        }
        Ok(PlanStep::Remove {
            system: PlanSystem::Rpm,
            name: name.clone(),
        })
    }

    fn kept(&self, _name: &PackageName) -> Result<Vec<Version>, OsRefusal> {
        Ok(self.0.lock().unwrap().kept.clone())
    }
}
