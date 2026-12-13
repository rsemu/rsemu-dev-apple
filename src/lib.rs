//! The `dev-apple` family's registration (`docs/split/design.md` §1.2,
//! row 43): the Apple 1's MC6821 and monitor socket, and the WDC parts of a
//! 6502 breadboard computer.
//!
//! Each device has its own feature gate. [`register`] adds the enabled
//! components to a catalog.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "dev-apple1")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-apple1")))]
pub mod apple1;

#[cfg(feature = "dev-wdc")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-wdc")))]
pub mod wdc;

pub mod machines;

/// Register the `dev-apple` components this build has with a
/// [`Catalog`](rsemu_core::machine::Catalog), under the family key `dev-apple`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none of them still
// compiles this module.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    c.versioned_family("dev-apple", crate::VERSION, |c| {
        #[cfg(feature = "dev-apple1")]
        c.add_classes(
            crate::apple1::register,
            crate::apple1::bind,
            crate::apple1::schemas(),
        )?;
        #[cfg(feature = "dev-wdc")]
        c.add_classes(
            crate::wdc::register,
            crate::wdc::bind,
            crate::wdc::schemas(),
        )?;
        machines::register(c)?;
        Ok(())
    })
}
