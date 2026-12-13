//! The `dev-apple` family's registration (`docs/split/design.md` §1.2,
//! row 43): the Apple 1's MC6821 and monitor socket, and the WDC parts of a
//! 6502 breadboard computer.
//!
//! The family spans two modules of [`crate::dev`], each under its own
//! feature, so its `register` lives here, always compiled, with one `#[cfg]`
//! arm per component.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Path-preserving imports (rsemu docs/split/design.md §1.1). The code here
// moved out of the rsemu monolith and still names `crate::core::…`,
// `crate::dev::…` and so on; these resolve those paths to the crates that
// hold them now. Transitional: the paths can be rewritten to the direct form
// at leisure.
#[allow(unused_imports)]
use rsemu_core as core;
#[allow(unused_imports)]
use rsemu_core::host;
#[allow(unused_imports)]
use rsemu_core::machine;
#[allow(unused_imports)]
pub(crate) mod cpu {
    #[cfg(feature = "rsemu-cpu-mos6502")]
    pub(crate) use rsemu_cpu_mos6502 as mos6502;
}
#[allow(unused_imports)]
pub(crate) mod dev {
    pub(crate) use crate as apple;
    #[cfg(feature = "dev-apple1")]
    pub(crate) use crate::apple1;
    #[cfg(feature = "dev-wdc")]
    pub(crate) use crate::wdc;
    pub(crate) use rsemu_core::dev::*;
    pub(crate) use rsemu_core::dt::fdt;
}

#[cfg(feature = "dev-apple1")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-apple1")))]
pub mod apple1;

#[cfg(feature = "dev-wdc")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-wdc")))]
pub mod wdc;

pub mod machines;

/// Register the `dev-apple` components this build has with a
/// [`Catalog`](crate::machine::Catalog), under the family key `dev-apple`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none of them still
// compiles this module.
#[allow(unused_variables)]
pub fn register(c: &mut crate::machine::Catalog) -> crate::core::Result<()> {
    c.versioned_family("dev-apple", crate::VERSION, |c| {
        #[cfg(feature = "dev-apple1")]
        c.add_classes(
            crate::dev::apple1::register,
            crate::dev::apple1::bind,
            crate::dev::apple1::schemas(),
        )?;
        #[cfg(feature = "dev-wdc")]
        c.add_classes(
            crate::dev::wdc::register,
            crate::dev::wdc::bind,
            crate::dev::wdc::schemas(),
        )?;
        machines::register(c)?;
        Ok(())
    })
}
